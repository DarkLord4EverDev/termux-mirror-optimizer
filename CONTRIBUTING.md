# Contributing

Thanks for taking an interest in Termux Mirror Optimizer. Bug reports, documentation, tests and code contributions are welcome.

## Before making a change

- Check existing issues and pull requests for related work.
- For a significant change, open an issue first to discuss the approach.
- Keep changes focused. A pull request should solve one problem or add one related feature.
- Do not change a user's APT configuration without an explicit action in the program.

## Development setup

Install Rust and Cargo, then clone the repository:

```sh
git clone https://github.com/DarkLord4EverDev/termux-mirror-optimizer.git
cd termux-mirror-optimizer
```

Run the same checks used by CI before submitting:

```sh
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
```

## Pull requests

Please include:

- A clear explanation of the problem and the change.
- Tests for new behaviour where practical.
- Documentation updates when commands or user-visible behaviour change.
- Relevant platform details, especially when behaviour differs on Android or Termux.

Use Conventional Commits for pull request titles and squash commit messages so automated releases can determine the version bump:

- `fix:` for backward-compatible bug fixes (patch release).
- `perf:` for performance improvements (patch release).
- `feat:` for backward-compatible features (minor release).
- `!` or a `BREAKING CHANGE:` footer for breaking changes (major release).
- `docs:`, `style:`, `ci:`, `chore:` and similar non-release changes do not trigger a release by themselves.

After a qualifying change reaches `main`, automation calculates the next semantic version, updates `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`, and opens a version-bump pull request. That pull request is automatically merged after required CI checks pass. The Android release workflow then builds all four supported ABIs, verifies their SHA-256 checksums, and publishes the GitHub Release. No manual release approval or tag creation is needed.

The versioning workflow uses the `RELEASE_PLEASE_TOKEN` Actions secret so its pull requests trigger normal CI checks. The token needs repository Contents and Pull requests read/write access.

## Reporting bugs

Use the bug report form where possible. Include the command you ran, the output you received, the output you expected, and relevant environment details. Remove personal information such as credentials, tokens and private network details before posting logs.

## Scope

Termux is the primary target. Keep Termux-specific paths and APT operations separate from code that could be reused by forks targeting other package repositories.
