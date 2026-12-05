# Applications in repositories of their own

A spark-ui application that is larger than a sample of this repository lives in a repository of
its own.
Such a repository has spark-ui as a git submodule and reuses its build setup and its CI from this
repository, so that a new application is cheap to set up and builds exactly as the framework does:

| What | Where it comes from |
|---|---|
| The framework crates | path dependencies into the submodule (`SparkUI/src/...`) |
| Workspace dependencies and their pinned versions | `[workspace.dependencies]` of spark-ui's `Cargo.toml`, copied by `scripts/apps/sync-workspace.py` |
| Profiles (release and dist, which abort on panic, release-unwind and dist-unwind, fast-release, browser with its per-package levels) | the `[profile.*]` sections of spark-ui's `Cargo.toml`, copied by the same script |
| The cargo configuration of the browser target | spark-ui's `.cargo/config.toml`, included by the application's `.cargo/config.toml` |
| Compiler cache and build-tool optimisation | spark-ui's opt-in `.cargo/compiler-cache.toml` and `.cargo/build-tools.toml` |
| The browser site | `scripts/build-browser.sh` with `SPARK_UI_BROWSER_WORKSPACE` |

## 1. Layout

```
MyApp/
  SparkUI/                     the submodule (https://github.com/spark-ui-rs/spark-ui.git)
  .cargo/config.toml           includes SparkUI/.cargo/config.toml
  Cargo.toml                   the workspace, with the SparkUI blocks
  Cargo.lock                   committed (CI builds with --locked)
  src/... or MyApp/...         the crates of the application
  MyApp.Browser/               the browser host: a binary package with wwwroot/
  README.md, LICENSE, NOTICE.md
```

The submodule must be at `SparkUI/`: the scripts and actions of the application find the browser
toolchain action of the submodule at that path.

```
git submodule add https://github.com/spark-ui-rs/spark-ui.git SparkUI
```

## 2. The workspace manifest

The application's root `Cargo.toml` is a workspace of its own. Cargo takes neither profiles nor
workspace dependencies from another workspace, so spark-ui's are copied into it, between markers,
by `scripts/apps/sync-workspace.py`. The script writes the blocks when they are missing; the CI of
the application fails when they differ from the pinned submodule
(`sync-workspace.py --check`). Nothing in the blocks is edited by hand.

```toml
[workspace]
resolver = "2"
members = ["MyApp", "MyApp.Desktop", "MyApp.Browser"]
exclude = ["SparkUI"]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.89"
license = "MIT"
repository = "https://github.com/<owner>/<app>"

[workspace.dependencies]
# >>> SparkUI workspace dependencies (written by SparkUI/scripts/apps/sync-workspace.py ...)
# <<< SparkUI workspace dependencies
# The dependencies of the application itself follow the block.
serde = { version = "1", features = ["derive"] }

# >>> SparkUI profiles (written by SparkUI/scripts/apps/sync-workspace.py ...)
# <<< SparkUI profiles
```

`exclude = ["SparkUI"]` is required: cargo makes every path dependency below the workspace root a
member of the workspace, and the framework crates belong to spark-ui's workspace.

```
python3 SparkUI/scripts/apps/sync-workspace.py           # write the blocks
python3 SparkUI/scripts/apps/sync-workspace.py --check   # what CI runs
```

- **Dependencies.** The block is spark-ui's `[workspace.dependencies]` with every `path` made
  relative to the application (`SparkUI/src/SparkUI.Base`). The crates of the application state
  `spark-ui-base = { workspace = true }`, exactly as the samples of this repository do, and take
  third-party crates that spark-ui pins (for example `wasm-bindgen`, whose command-line tool the
  browser toolchain installs at that exact version) from the same block. Samples-only helper crates
  of this repository (`SparkUI/samples/SampleSupport`, `SampleBuild`, `SampleTesting`) are path
  dependencies.
- **Profiles.** `release` (thin LTO), `fast-release` (for running locally), `dist` (what is shipped
  and measured, with the theme crates at `opt-level = "z"`; docs/binary-size.md, section 4.14) and
  `browser` (size-optimised, with the per-package optimisation levels of the framework's hot
  crates; docs/porting/browser-platform.md, section 18), with `release-unwind` and `dist-unwind`.
  Cargo reads profiles only from the root manifest of the workspace it builds, so these settings
  reach the application through the block alone: without it a `dist` build of the application is
  its own profile (or none), with every crate at the level it states and unwinding on panic.
  Cargo warns about a per-package override whose package the application does not use (for
  example the Vello crates); the warning is harmless. An application outside such a repository
  (from crates.io or a git dependency) copies the sections by hand (docs/binary-size.md,
  section 6).
- **Lock file.** Start `Cargo.lock` from spark-ui's, so that the application resolves the same
  versions the framework is tested with, then let cargo prune and complete it:

  ```
  cp SparkUI/Cargo.lock Cargo.lock
  cargo metadata --format-version 1 > /dev/null
  ```

## 3. Cargo configuration

`.cargo/config.toml` of the application includes spark-ui's (the link settings of the
`wasm32-unknown-emscripten` target):

```toml
include = ["../SparkUI/.cargo/config.toml"]
```

`include` needs a recent cargo: the version the browser toolchain is pinned to
(`scripts/browser/setup.sh`) reads it, older versions ignore the key (which matters only for the
browser target). `scripts/build-browser.sh` sees the include and does not pass the file
a second time; without it, the script passes the file with `--config`.

The opt-in files of spark-ui work for the application as they do here
(docs/build-performance-profile-tuning.md):

```
cargo --config SparkUI/.cargo/compiler-cache.toml build --locked   # sccache as rustc wrapper
cargo --config SparkUI/.cargo/build-tools.toml build --locked      # optimised source scanner
```

### The Graphite Metal ownership fix

On macOS spark-ui draws with Skia's Graphite on Metal, and the Skia that `skia-bindings` 0.153.3
publishes leaks the shader functions and descriptors of every Metal pipeline it makes (#622;
`docs/media/MACOS-VERIFICATION.md`, "Graphite dependency ownership"). The spark-ui repository fixes
it with a patched copy of the binding (`external/rust-skia-bindings`, `SPARK_UI-PATCH.md`), which
builds Skia from source with the fix on macOS, chosen by a `[patch.crates-io]` of its root
manifest. Cargo applies a patch only in the workspace that declares it:

- **An application with spark-ui as a submodule** gets it from `sync-workspace.py`, which copies the
  `[patch.*]` sections of spark-ui's manifest into the settings block, with the path made relative
  to the application (`SparkUI/external/rust-skia-bindings`). Nothing else is needed.
- **An application built from the published crates** has to declare the patch itself, until a
  released `skia-bindings` carries the fix. The binding of the spark-ui release the application
  uses is the one to take: copy `external/rust-skia-bindings` of that release into the application
  (for example as `third_party/skia-bindings`) and name it in the root manifest:

  ```toml
  [patch.crates-io]
  skia-bindings = { path = "third_party/skia-bindings" }
  ```

  The build of the binding on macOS then needs what a source build of Skia needs (the command-line
  tools of Xcode, Python and Ninja, and the network the first time, for Skia's sources).

**How a build tells.** The patched binding passes `graphite_metal_ownership=fixed` to the crates
that depend on it, and `spark-ui-skia` is built knowing it. Without it, the build of
`spark-ui-skia` warns (cargo shows the warnings of path dependencies only), the platform logs a
warning when it makes its first Graphite context (area `Visual`), and
`spark_ui_skia::graphite_metal_ownership_fixed()` answers `Some(false)` (`None` where the build has
no Graphite on Metal), which a test of the application can assert.

**iOS.** The patched binding applies the fix to builds for macOS (`darwin`) only; a build for iOS
takes Skia's published archive, with or without the patch, and its pipelines leak as well
(`graphite_metal_ownership_fixed()` says `Some(false)` there).

## 4. Conventions

The rules of the port hold in the application as well, and its CI checks them:

- The name of the upstream framework appears only in `docs/`, `scripts/` and `NOTICE.md` files.
- Thread-local variables are declared with `spark_ui_base::spark_thread_local!`, never with
  `thread_local!` (docs/porting/android-platform.md, section 5.1).
- Every cargo command of CI runs with `--locked`.
- Application code uses Rust and std types (`Duration`, std collections, `Result` with `...Error` types, futures, `Drop`/RAII), while the spark-ui APIs it calls keep their .NET-like names (docs/porting/PORTING-GUIDE.md, "API shape: .NET names, Rust types").
- `NOTICE.md` keeps the license and copyright of the work the application is derived from; the
  application itself is MIT (`LICENSE`).

## 5. The browser host

The browser host is a binary package with a `wwwroot/` directory next to its manifest, like
`samples/ControlCatalog.Browser` and the hosts in the application repositories: a `#[wasm_bindgen]`
entry point that starts the application with `start_browser_app`, and a host page whose script
loads the module through `spark-ui-loader.js` and calls the entry point. The site is built with the
script of the submodule:

```
source ~/browser-tools/env.sh     # the pinned toolchain (SparkUI/scripts/browser/setup.sh)
SPARK_UI_BROWSER_WORKSPACE=$PWD SparkUI/scripts/build-browser.sh my-app-browser
```

The site is written to `target/browser/my-app-browser`; serve that directory with any static web
server. `node SparkUI/scripts/apps/smoke-site.mjs target/browser/my-app-browser` runs the smoke test of
CI against it (Chrome is found on the system, or set `CHROME`).

### Android and iOS hosts

spark-ui's packaging scripts build an application of another workspace in the same way:

```
SPARK_UI_ANDROID_WORKSPACE=$PWD SparkUI/scripts/android/apk.sh package --package my-app-android \
    --label "My App" --application-id org.example.myapp --permission android.permission.INTERNET
SPARK_UI_IOS_WORKSPACE=$PWD SparkUI/scripts/ios/bundle.sh --package my-app-ios --bin my-app-ios \
    --name "My App" --bundle-id org.example.myapp
```

The Android host is a `cdylib` package (its library is the package name with `-` as `_`), the iOS
host a binary; the prerequisites are those of the spark-ui scripts (the SDK and NDK of
`scripts/android/env.sh`, Xcode).

## 6. Updating spark-ui

```
git -C SparkUI fetch origin && git -C SparkUI checkout origin/main
python3 SparkUI/scripts/apps/sync-workspace.py
cargo metadata --format-version 1 > /dev/null     # updates Cargo.lock for the new framework
git add SparkUI Cargo.toml Cargo.lock && git commit
```

An application may pin the submodule to a branch of a pull request of spark-ui while it needs a
change that is not merged yet, and moves back to main when the pull request is merged.
