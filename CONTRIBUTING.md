# Contributing to Belcantok

[English](./CONTRIBUTING.md) | [日本語](./CONTRIBUTING.ja.md)

## License

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under MIT OR Apache-2.0, without any additional terms or conditions.

## Development Workflow

### Branches and Pull Requests

- Development takes place on the `main` branch.
- Direct pushes to `main` are not allowed. Always create a branch and open a pull request.
- To be merged, a pull request must pass all status checks and receive at least one approval.

### Local Checks

Before opening a pull request, run the following commands locally:

```bash
cargo test --locked --workspace -- --nocapture
cargo clippy --tests --workspace --locked
cargo +nightly fmt
yamlfmt -lint ./.github/workflows/*.yaml  # Only if you changed Actions files
```

### Adding Dependencies

If you add a dependency, also run the following command:

```bash
cargo audit
```

Note that dependencies with copyleft licenses cannot be added.

### Commit Messages and Pull Request Titles

Commit messages and pull request titles must follow [`@commitlint/config-conventional`](https://github.com/conventional-changelog/commitlint/tree/master/%40commitlint/config-conventional). The following types are available:

| type       | Description                                                                          |
| ---------- | ------------------------------------------------------------------------------------ |
| `feat`     | A change that adds a new feature                                                     |
| `fix`      | A change that fixes a bug                                                            |
| `docs`     | Documentation-only changes                                                           |
| `style`    | Changes that do not affect the meaning of the code (whitespace, formatting, missing semicolons, etc.) |
| `refactor` | A code change that neither fixes a bug nor adds a feature                            |
| `perf`     | A code change that improves performance                                              |
| `test`     | Adding missing tests or correcting existing tests                                    |
| `build`    | Changes that affect the build system or external dependencies                        |
| `ci`       | Changes to CI configuration files and scripts                                        |
| `chore`    | Other changes that don't modify src or test files                                    |
| `revert`   | A change that reverts a previous commit                                              |
