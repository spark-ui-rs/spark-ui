# Changelog

All notable changes to spark-ui are recorded in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). All crates of the workspace are released together at one version. The crates are not published to a registry: an application depends on them by git or by path ([docs/release.md](docs/release.md)). Every change of a public signature records its migration under `### Migration`: the old type, the new type, and the conversion.

## [Unreleased]

## [0.6.0-preview.1]

### Added

- The workspace of spark-ui: the framework crates, the platform hosts, the themes, the samples and the tests, trimmed to what spark-ui carries.
- The scripted rename to spark-ui (`tools/rename`) and the leftover scan that proves the tree holds no name of the imported sources.
- The public repository `spark-ui-rs/spark-ui`: the workspace published as one commit, with the notices and licences of the sources it carries.
- Continuous integration on the public runners: the Windows build and tests, and Clippy on every leg, including the Skia leg.
- The Windows Skia baseline: the Skia leg builds against a pinned LLVM 22.1.8 libclang, fetched from its pinned source and checked before the build.
- The release button (`release.yml`, started by hand on `main`): it checks the release rules, tags the checked commit, creates the GitHub release with this section as its body, and pushes the branch that raises the workspace to the next preview. No crate is published to a registry ([docs/release.md](docs/release.md), section 7).

### Migration

Nothing to migrate: this is the first preview.
