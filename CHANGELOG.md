# Changelog

Notable changes to this project are recorded here.

This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and uses [Semantic Versioning](https://semver.org/).



## [0.2.1] - 2026-12-06

### Fixed

- fix(ci): repair automatic versioning workflow (#16)

## [0.2.0] - 2026-12-06

### Added

- feat: add mirror diagnostics and JSONL logs (#10)

## [0.1.1] - 2026-12-07

### Added

- Bounded parallel mirror availability checks with configurable concurrency.
- Compact, terminal-aware progress display and phone-friendly result summaries.
- `--all` output for inspecting individual mirror results.

### Changed

- Mirror checks now use concurrent requests by default, reducing total check time.

## [0.1.0] - 2026-12-07

### Added

- Initial Rust command-line application.
- `doctor` command for a basic Termux environment check.
- Mirror catalogue discovery and listing from Termux's installed mirror definitions.
- Sequential HTTP availability checks with a descriptive User-Agent and configurable timeout.
- Benchmarking notes that distinguish response time from download throughput.
- Project documentation and contribution guidelines.
