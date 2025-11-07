# Contributing to apxy

Thank you for your interest in contributing to apxy! 🎉

## Development Setup

### Prerequisites

- Rust 1.70 or later
- cargo

### Clone and Build

```bash
git clone https://github.com/talkincode/apxy
cd apxy
cargo build
```

### Run Tests

```bash
cargo test
cargo clippy
cargo fmt --check
```

## Making Changes

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes
4. Run tests: `cargo test`
5. Format code: `cargo fmt`
6. Check lints: `cargo clippy`
7. Commit: `git commit -am 'Add some feature'`
8. Push: `git push origin feature/my-feature`
9. Create a Pull Request

## Code Style

- Follow standard Rust formatting (use `cargo fmt`)
- Keep functions small and focused
- Add comments for complex logic
- Update documentation for API changes

## Pull Request Process

1. Update README.md if needed
2. Update version in Cargo.toml following semver
3. Ensure CI passes
4. Request review

## Report Bugs

Open an issue with:

- OS and architecture
- apxy version
- Steps to reproduce
- Expected vs actual behavior

## Feature Requests

Open an issue describing:

- The problem you're trying to solve
- Your proposed solution
- Any alternatives considered

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
