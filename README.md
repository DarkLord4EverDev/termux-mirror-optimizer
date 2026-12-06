# Termux Mirror Optimizer

Termux Mirror Optimizer helps you find a Termux package mirror that performs well on your connection.

The project is being developed with Termux as its primary target. Mirror performance varies with network, location, routing and time, so the aim is to measure mirrors from the device that will use them rather than rely on geographic distance or a fixed recommendation.

The command-line program is named `tmo-mirrors`.

## Status

**Early development.** The current version can inspect the mirror catalogue installed by Termux and run lightweight availability checks. Download-throughput benchmarking and APT configuration are not implemented yet.

## Goals

- Discover mirrors from the official Termux mirror information installed on the device.
- Check whether a mirror serves the required Termux repository.
- Measure response time, download throughput and reliability from the user's device.
- Rank mirrors using measured results.
- Make changing APT sources an explicit operation, with a backup and a way to restore the previous configuration.
- Keep the benchmarking code separate from Termux-specific integration so that forks can adapt it to other repositories.

A mirror that is fastest for one connection may not be fastest for another. Results should be treated as local measurements, not a global ranking.

## Install

Install the latest prebuilt build from Termux:

```sh
curl -fsSL https://tmo-mirrors.pages.dev/install | bash
```

The installer selects a build for the device architecture, verifies its SHA-256 checksum, and installs it to `$PREFIX/bin`. If no compatible release has been published yet, use the build-from-source instructions below.

## Requirements

- Termux on Android.
- Rust and Cargo to build from source.

## Build

Install Rust and Cargo in Termux, then clone and build the project:

```sh
pkg install rust git
git clone https://github.com/DarkLord4EverDev/termux-mirror-optimizer.git
cd termux-mirror-optimizer
cargo build --release
```

The executable will be created at:

```text
target/release/tmo-mirrors
```

## Commands

Show basic environment information:

```sh
tmo-mirrors doctor
```

List mirrors from the installed catalogue:

```sh
tmo-mirrors mirrors list
tmo-mirrors mirrors list --group asia
```

Check mirror availability:

```sh
tmo-mirrors check
tmo-mirrors check --group asia
tmo-mirrors check --timeout 6
tmo-mirrors check --jobs 20
tmo-mirrors check --all
# Explain failed requests
 tmo-mirrors check --diagnose
# Save per-mirror results as JSON Lines
 tmo-mirrors check --log-file mirror-diagnostics.jsonl
# Show failures and save the log
 tmo-mirrors check --diagnose --log-file mirror-diagnostics.jsonl
```

The availability check sends concurrent, lightweight `HEAD` requests (10 at a time by default). It only falls back to a one-byte range `GET` when a server explicitly does not support `HEAD`. Interactive terminals show a compact progress indicator and a phone-friendly summary with the five fastest responding mirrors. Use `--all` to include every result. Add `--diagnose` to show failure categories and request errors. Add `--log-file PATH` to save one JSON Lines record per mirror, including the checked URL, HTTP method, elapsed time, status, and any failure details. When output is redirected, progress animation is disabled.

This check measures response time, not download throughput. These commands do not change APT sources or other system settings. See [the benchmarking notes](docs/benchmarking.md) for the test methodology.

## Development

Run the same checks used by CI:

```sh
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
```

See [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. The [changelog](CHANGELOG.md) records user-visible changes.

## License

Termux Mirror Optimizer is licensed under the [MIT License](LICENSE).
