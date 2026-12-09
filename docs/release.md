# Versions and packaging

How the crates of the workspace are versioned, what each manifest states, which notices travel with the code, the native build requirements and the platform benchmark gates a release passes. The crates are not published to a registry: an application depends on them by git or by path.

## 3. Version scheme

**Semantic versioning, one version for the whole workspace, previews as pre-releases.** The previews are `0.1.0-preview.1`, `0.1.0-preview.2`, ... and then `0.1.0`. In the order of semantic versioning `0.1.0-preview.1 < 0.1.0-preview.2 < 0.1.0`; the numeric identifier after `preview.` is compared as a number, so `preview.10` follows `preview.9`.

Why pre-release identifiers and not `0.1.0`, `0.1.1`, ...: Cargo treats `0.1.x` versions as compatible with one another, and a preview is not compatible with the one before it. A pre-release says so, and Cargo never selects a pre-release unless the requirement names one: `spark-ui-base = "0.1"` does not match `0.1.0-preview.1`. Nobody gets a preview by accident, and when `0.1.0` is tagged, requirements written for it never fall back to a preview.

**The crates of the workspace are pinned to one another exactly.** A requirement that names a pre-release without `=` (`"0.1.0-preview.1"`) is a caret requirement: it matches that preview, every later preview of `0.1.0`, and `0.1.x` releases. Cargo would then be free to build `spark-ui-controls 0.1.0-preview.1` against `spark-ui-base 0.1.0-preview.3`, which was never built or tested together and, between previews, will not compile. So every dependency between crates of the workspace is `version = "=<the version of the workspace>"`: the crates of a version resolve only as the set they were built as. The crates are not published to a registry: an application depends on them by git (`git = ..., tag = ...`) or by path, and names one revision for every spark-ui crate.

After `0.1.0` the scheme repeats for the next minor version: its previews are `0.2.0-preview.1`, `0.2.0-preview.2`, ... and then `0.2.0`; a fix of `0.1.0` that keeps its public API would be `0.1.1`. While the workspace is at a preview of a minor version, the public API may change in any part (the API gate compares nothing until the release of that minor version, section 3.1).

The exact pins stay when `0.1.0` is tagged. They can be relaxed to caret requirements once the crates keep semantic versioning towards one another individually, which is a later decision.

**One place.** The version is stated in `[workspace.package]` of the root manifest, which every member inherits (`version.workspace = true`), and in the `version` keys of the path dependencies in `[workspace.dependencies]`, which every member uses (`workspace = true`). One script writes both and verifies the result:

```sh
scripts/release/set-version.sh 0.1.0-preview.2
```

It rewrites the root manifest, runs `cargo update --workspace` (which brings the crates of the workspace in `Cargo.lock` to the new version and moves no other package), and fails if a crate does not have the new version or a dependency between crates of the workspace is not pinned to it. The check of the continuous integration fails for the same reasons, so a crate that states its own version or its own requirement is found when it is added.

### 3.1 API stability

Within a minor version the public API of the crates only grows: `0.4.x` adds members and types and changes or removes none, and neither the default value of a property nor its default binding mode changes. Two checks of the continuous integration enforce it on every pull request that changes more than documentation:

- **Signatures** (job `api-signature` of `ci.yml`, on a pull request push that changes code, Linux only): `scripts/api-gate/semver_checks.py` runs [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) for the library crates the push touched (`signature_diff.py --changed-libs`) against the sources of the previous head of the pull request (`--baseline-rev`), with the release type `minor`. It does not let cargo-semver-checks build each crate on its own (74 crates, each compiling its dependencies again, took hours): it documents all the crates as rustdoc JSON in one `cargo doc` for the pull request and one for the baseline (a worktree of the baseline commit), with the features cargo unifies for them, and runs cargo-semver-checks on the two JSON files of each crate. A crate the baseline does not have is not checked. Called without `--baseline-rev`, the script compares nothing, says so and passes: that is how the release button (section 7) runs it while the workspace is at a preview. The lints `constructible_struct_adds_field` and `repr_c_plain_struct_fields_reordered` are not counted for the `*VTable` structs that `spark_class!` writes: they are the dispatch machinery of the class model, every new virtual member adds a field to its table, and no application constructs one. `constructible_struct_adds_field` is not counted either for the metadata structs `MarkupType` (spark-ui-base) and `TypeModel` (spark-ui-build-scan), which are built only through `MarkupType::new` and `TypeModel::new` with the struct update syntax and grow with the compiler metadata of the markup compiler. `enum_variant_added` is not counted for the enum `GraphicsEffect` (spark-ui-base), the effect descriptions of the WinUI composition API, which gain the Win2D effects of the WinUI materials; it becomes `#[non_exhaustive]` in the next minor version. Every other result counts.
- **Defaults of properties** (`property_defaults_tests` of `spark-ui-controls`, run by the Linux job of `ci.yml`): the owner, name, value type, default value, default binding mode and inheritance of every styled and attached property of the public types of `spark-ui-base` and `spark-ui-controls`, and every type whose default or binding mode of a property differs from its base type's, compared with the checked-in `src/SparkUI.Controls/property_defaults.snapshot`. A changed or removed line fails as a break; an added line fails until the snapshot records it, which a pull request that adds properties does by regenerating it:

  ```sh
  SPARK_UI_UPDATE_PROPERTY_DEFAULTS=1 cargo test -p spark-ui-controls --lib property_defaults
  ```

A change that has to break the API waits for the next minor version. While the workspace is at a preview of it (`0.5.0-preview.1` on `main` after `0.4.0`), the release button runs the gate without a baseline, so it compares nothing and says so: the previews may change any part of the API, and that is where such a change lands. The branch of a release (`release/0.4.x`) stays at `0.4.x` and keeps the gate for its fixes. When a release starts a minor version (`0.5.0`), its pull request sets `BASELINE_VERSION` and `BASELINE_COMMIT` of the script to that release, and the gate compares again.

## 4. Metadata

`crates.py check` requires of every crate it lists: `description`, `license`, `repository`, `readme`, `keywords` (at most five) and `categories`, and the group of the README table. `homepage`, `readme`, `keywords` and `categories` are stated once in `[workspace.package]` and inherited; the build crates, the interop crates and `xamlx` state keywords and categories of their own. The `readme` is the README of the repository: Cargo copies a readme from outside the package directory into the package.

The descriptions are one line each. Every manifest says `publish = false`: the crates are not uploaded to a registry, so no name is reserved and no registry page is linked.

No crate has a git dependency. The `links` keys (the crates that export a type model or compiled markup to the build scripts of their dependents) are unique, which `crates.py check` verifies.

## 5. Licence and notices

Every crate states its `license`. Cargo accepts that key alone, but the licence text and the attributions have to travel with the code: the notices of the projects whose code is carried live in the `NOTICE` files, and the component-level notices refer to the notice at the root of the repository. A package holds only files of its own directory, so every crate directory has two symbolic links, which `cargo package` follows:

| In the package | Is |
|---|---|
| `LICENSE` | the `LICENSE` of the repository |
| `NOTICE-PROJECT.md` | the `NOTICE.md` of the repository (the project-wide attributions and licence texts) |
| `NOTICE.md` | the notice of the crate itself, where it has one (and the notices next to the code they cover, in its subdirectories) |

For `xamlx`, whose notice is at `external/XamlX/NOTICE.md`, above the package directory, `NOTICE.md` of the package is a link to it. The package of `spark-ui-native` also holds `native/NOTICE.md`, the notice of the native library.

The links are needed for packaging only. A checkout without symbolic links (Git for Windows without the permission to create them) builds and tests as before; packages are assembled on Linux and macOS.

`crates.py check` fails for a crate without the two links.

### 6.1 Native build requirements

What someone who depends on the crates by git or by path needs, beside Rust 1.89:

- **Skia** (`spark-ui-skia`, through `skia-safe`): its build downloads a prebuilt Skia for the target and feature set, or builds Skia from source when there is none (which needs Python, a C++ toolchain, network access and a long time). The feature sets spark-ui asks for have prebuilt binaries on macOS (Graphite on Metal) and for the browser (Ganesh on WebGL). Nothing of Skia is in the package.
- **HarfBuzz** (`spark-ui-harfbuzz`, through `harfbuzz-sys` with its bundled sources): built from source, needs a C++ compiler.
- **The macOS platform** (`spark-ui-native`): the build script generates the interop bindings from `spk.idl` and compiles the Objective-C++ library with the system compiler; the Xcode command line tools are needed. Everything it compiles is in the package.
- **The browser platform** (`spark-ui-browser`): Rust 1.93 or later, the `wasm32-unknown-emscripten` target, Emscripten, and the `wasm-bindgen` command-line tool at the exact version the workspace pins (`docs/porting/browser-platform.md`). The script module of the host page (`webapp/`) is in the package; the scripts that assemble a site (`scripts/build-browser.sh`) are in the repository and not in any package, which is a known limitation of the preview.

## 7. The release button

The workflow `Release` (`.github/workflows/release.yml`) is started by hand (Actions, "Release", "Run workflow") on `main`, by the owner named in `.github/maintainers.toml`; any other ref or user stops at the guard. It takes no input: the version is the one `scripts/release/crates.py version` reads from the root manifest. It has four jobs, one after the other: `guard`, `check`, `release`, `bump`. Only `release` and `bump` hold `contents: write`; nothing is published to crates.io and the run opens no pull request.

**`check` writes nothing.** It prints every rule the commit does not meet, one line each (`release X of <sha>: <check> — <state>`), and fails when there is one:

- **Baseline green** (ADR-0039 D1): the newest `Baseline` run on the commit is completed and succeeded, and so did each of its jobs `Measure (ubuntu-24.04)`, `Measure (macos-15)`, `Measure (windows-2025)` and `Skia (windows-2025)`. A skipped job is not green.
- `crates.py check` and `crates.py readme --check`, and the API gate (section 3.1) with no baseline.
- The version is a preview (`X.Y.Z-preview.N`); a stable version is out of scope.
- `CHANGELOG.md` has a section for the version that is not empty and fits the release body (125 000 characters).
- Neither the tag `vX` nor a release of that name, draft or not, exists.

**`release` makes the tag and the release.** It reads the absences again, creates a draft release with the changelog section as its body, publishes it with the lightweight tag `vX` on the commit that was checked, and reads the tag back. When a step fails it deletes the draft and the tag it made, and nothing else: an object it did not make is never touched.

**`bump` raises the workspace** to the next preview (`crates.py next-preview`, `scripts/release/set-version.sh`) in one commit by `github-actions[bot]`, pushed to the branch `release/bump-<next version>`. The workflow cannot open the pull request (the token has no `pull-requests` grant): the summary of the run prints the `gh pr create` line, and the owner opens it with their own login so that the CI of the pull request runs. A branch that already exists makes the push fail and changes nothing.

**Before the pull request of the bump is opened**, whoever opens it checks the branch against the run (`git fetch origin release/bump-<next version>`, then `git rev-parse FETCH_HEAD`, `git rev-parse FETCH_HEAD^` and `git diff --name-only FETCH_HEAD^ FETCH_HEAD`): the head is the commit the summary of the run names, its parent is the commit that was released, and the diff touches `Cargo.toml` and `Cargo.lock` and no other file. A branch that fails one of the three was not made by the run, and no pull request is opened from it.

**What a failure leaves.** A failed `check` leaves nothing. A failed `release` leaves nothing it made. A failed `bump` leaves the tag and the release: the version is published, and the bump is made by a pull request by hand. Rerun nothing after a published release; the tag exists and the check stops a second one.

**Before the press.** The section `## [X]` of `CHANGELOG.md` is drafted in a pull request that is merged before the button is pressed: the entries of `[Unreleased]` move under it, and the first one, `## [0.6.0-preview.1]`, comes with the pull request that adds the button. The workflow does not write the changelog, and an entry added to `[Unreleased]` after that pull request is not in the release unless it is moved under the section before the press.

### 8.4 The platform benchmark gates

A release is made only after the performance gate (`scripts/perf/gate.py`; `docs/porting/desktop-performance.md`, sections 8.1 and 8.2) has passed on every supported platform, against the release before it. The continuous integration does not run it: it measures, and a measurement needs a machine that does nothing else. Whoever makes the release runs it, one platform after the other, and puts the table of each (`--markdown`) into the pull request of the release.

| Platform | Where | What runs |
|---|---|---|
| macOS | the machine of the release | every suite on the build that ships: `python3 scripts/perf/gate.py --profile dist --base <base> --copy-gate --markdown <file>` |
| Linux | a machine or a virtual machine with a display (`xvfb-run -a`) | every suite, the same command; with a copy of the sources, `--base-dir <copy of the base>` |
| Windows | a machine or a virtual machine, in the session of a signed-in user | every suite, the same command; with a copy of the sources, `--base-dir <copy of the base>` |
| Android | an emulator, or a device | the window suite: `--only window --window-device android` |
| iOS | a simulator | the window suite: `--only window --window-device ios` |
| Browser | headless Chrome | the browser suite on the site of the commit: `--only browser --browser-site <folder or address>`, with `--browser-base-site` when a site of the base exists; a folder is opened without the render thread, an address as it is given, so the published site of a module with threads is `<address>/?Threads=false` |

- **The base** is the tag of the release before, where the benchmark packages of the candidate build in it (`--copy-gate` copies them into the base, so that both sides run the same benchmark code). Where they do not, it is the first commit of `main` after that tag in which they build; the table then names it, and the release notes say what the comparison leaves out.
- **Passed** means the exit status 0 on each platform. A metric over its tolerance that is meant (a feature that costs what it gives) is named in the release notes with its numbers; one that is not meant is fixed first, and the fix comes with a test and, where a number can show it, with a line of the gate (as section 9.56 of the performance document did for the page switches of the browser).
- **One at a time.** A virtual machine, an emulator and a simulator are measured alone, with nothing else running on the machine below them, and a build never runs beside a measurement. The numbers of one platform are compared with its own base only.
- **A fix is measured wherever its code runs.** A change made for one platform of a rendering backend (WebGL in a browser, for instance) runs on the others of that backend as well (OpenGL on Android and Linux), and is measured there before it is merged: the first run of these gates found, on Android, what the fix for the page switches of the browser cost a still scene (section 9.56 of the performance document).
- **A platform that cannot be measured** (no machine for it at the time of the release) is named in the release notes as not measured. It is not left out silently.
