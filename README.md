# Belcantok

[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/18911/badge)](https://www.bestpractices.dev/projects/18911)

[日本語](README.ja.md)

Belcantok is a small, statically typed programming language. Its compiler,
`belc`, translates a Belcantok source file to C23 and then uses Clang to turn
the C into an executable.

The language is developed step by step, starting from a small core. Version
0.2.0 has functions, variables, sized integer types, `bool`, type aliases,
`if`, `while` and `for`. In debug builds, integer overflow, division by zero
and out-of-range conversions stop the program with the position in the source
instead of going unnoticed.

```
fn gcd(a: int, b: int) -> int {
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    return a;
}

fn main() {
    print gcd(48, 18);
}
```

## Getting the compiler

There are no prebuilt binaries yet. Build the compiler from source.

You need:

- [Rust](https://www.rust-lang.org/tools/install). The version in
  `rust-toolchain.toml` is installed automatically by `rustup`.
- [Clang](https://clang.llvm.org/) with C23 support, available as `clang` on
  your `PATH`. Clang 18 is the version used in development.

```
git clone https://github.com/KaiTomotake/belcantok.git
cd belcantok
cargo build --release
```

The compiler is written to `target/release/belc` (`belc.exe` on Windows). The
`locales` directory next to it holds the translations of its messages, so keep
the two together if you move the executable.

## Usage

Save the program above as `main.belc`, then compile and run it:

```
belc build main.belc
./build/debug/main
```

This prints `6`. The generated C source is kept next to the executable as
`build/debug/main.c`.

## Documentation

- [Command-line reference](docs/cli.md): the commands, options, environment
  variables, output files and exit codes of `belc`.
- [Language reference](docs/language.md): the syntax and behavior of the
  language.
- [Changelog](CHANGELOG.md): what changed in each version.

## Feedback and contributing

- Report bugs and request features in the
  [issue tracker](https://github.com/KaiTomotake/belcantok/issues).
- To contribute changes, see [CONTRIBUTING.md](CONTRIBUTING.md).
- To report a security vulnerability, see [SECURITY.md](SECURITY.md). Do not
  report vulnerabilities in public issues.

## License

Belcantok is licensed under either of the [MIT License](LICENSES/LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSES/LICENSE-APACHE), at your option.
