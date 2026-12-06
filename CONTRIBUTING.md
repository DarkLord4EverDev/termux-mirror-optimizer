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

Keep commit messages short and descriptive. Follow the style already used in the repository.

## Reporting bugs

Use the bug report form where possible. Include the command you ran, the output you received, the output you expected, and relevant environment details. Remove personal information such as credentials, tokens and private network details before posting logs.

## Scope

Termux is the primary target. Keep Termux-specific paths and APT operations separate from code that could be reused by forks targeting other package repositories.
