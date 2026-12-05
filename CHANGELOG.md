# Changelog

All notable changes to spark-ui are recorded in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). All crates of the workspace are released together at one version. The crates are not published to a registry: an application depends on them by git or by path ([docs/release.md](docs/release.md)).

## [Unreleased]

### Added

- The workspace of spark-ui: the framework crates, the platform hosts, the themes, the samples and the tests, trimmed to what spark-ui carries.
- The scripted rename to spark-ui (`tools/rename`) and the leftover scan that proves the tree holds no name of the imported sources.

### Migration

Every change of a public signature records its migration here: the old type, the new type, and the conversion.
