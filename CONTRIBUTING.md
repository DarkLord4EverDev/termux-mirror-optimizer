# Contributing

Thanks for taking an interest in Termux Mirror Optimizer. Contributions of bug reports, documentation, tests and code are welcome.

## Before making a change

- Check the existing issues and pull requests for related work.
- For a significant change, open an issue first so the approach can be discussed.
- Keep changes focused. A pull request should solve one problem or add one related feature.
- Do not include changes to a user's APT configuration without an explicit user action in the program.

## Development setup

Install Rust and Cargo, then clone the repository:

```sh
git clone https://github.com/DarkLord4EverDev/termux-mirror-optimizer.git
cd termux-mirror-optimizer
```

Run the checks before submitting:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## Pull requests

Please include:

- A clear explanation of the problem and the change.
- Tests for new behaviour where practical.
- Documentation updates when commands or user-visible behaviour change.
- Any relevant platform details, especially when a change behaves differently on Android or Termux.

Keep commit messages short and descriptive. Follow the style already used in the repository.

## Reporting bugs

Include the command you ran, the output you received, the output you expected, and relevant environment details. Remove personal information such as private mirror credentials, tokens and local network addresses before posting logs.

## Scope

Termux is the primary target. Keep Termux-specific paths and APT operations separate from code that could be reused by forks targeting other package repositories.
