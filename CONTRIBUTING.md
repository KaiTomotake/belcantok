# Contributing to Belcantok

[日本語](CONTRIBUTING.ja.md)

## Reporting bugs and requesting features

Open an issue in the
[issue tracker](https://github.com/KaiTomotake/belcantok/issues). For a bug,
include the source file that shows it, the command you ran, and what you
expected to happen.

Security vulnerabilities are reported differently. See
[SECURITY.md](SECURITY.md).

## Proposing changes

Every change, including those of the maintainer, goes through a pull request
to the `main` branch and is reviewed before it is merged.

1. Fork the repository and create a branch for your change.
2. Make the change and add tests for it (see [Tests](#tests)).
3. Run the checks listed under [Checks](#checks).
4. Open a pull request that says what the change does and why.

Commit messages follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), for
example `feat(parser): add support for if expressions`. A workflow checks
them on every pull request.

## Tests

Run the whole test suite from the root of the repository:

```
cargo test --workspace
```

The tests in `crates/belc/tests` compile Belcantok programs and run them, so
they need `clang` on your `PATH`.

A change that adds major new functionality must add tests for it to the
automated test suite in the same pull request. A change that fixes a bug
should add a test that fails without the fix.

## Checks

The following commands are run on pull requests and must pass. Each one is
run only when the pull request changes one of the files listed for it:

| Command | Run when the pull request changes |
|---|---|
| `cargo test --locked --workspace` | `crates/**`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` or `.github/workflows/**` |
| `cargo clippy --all-targets --workspace --locked -- --deny warnings` | `crates/**`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` or `.github/workflows/**` |
| `cargo +nightly-2026-11-17 fmt --check` | `crates/**`, `Cargo.toml`, `rustfmt.toml` or `.github/workflows/**` |

Formatting uses the nightly toolchain named above because `rustfmt.toml` uses
options that are not available on stable.
