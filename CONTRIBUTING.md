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

Use Conventional Commits for pull request titles and squash commit messages so automated releases can determine the version bump:\n\n- `fix:` for backward-compatible bug fixes (patch release).\n- `feat:` for backward-compatible features (minor release).\n- `!` or a `BREAKING CHANGE:` footer for breaking changes (major release).\n- `docs:`, `style:`, `ci:`, `chore:` and similar non-release changes do not trigger a release by themselves.\n\nKeep descriptions short and focused. Release Please maintains the changelog and version bump PR; maintainers review and merge that PR to publish a release.

## Reporting bugs

Use the bug report form where possible. Include the command you ran, the output you received, the output you expected, and relevant environment details. Remove personal information such as credentials, tokens and private network details before posting logs.

## Scope

Termux is the primary target. Keep Termux-specific paths and APT operations separate from code that could be reused by forks targeting other package repositories.
