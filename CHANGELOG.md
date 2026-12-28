# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-28

### Added

- Functions: `fn name(a: T) -> T { ... }`, with `return`, recursion and
  definitions in any order. A function without a return type returns nothing.
- Variables: `let x = 1;` and `let x: int = 1;`. Every variable is mutable, and
  a name can be declared again in the same scope.
- Assignment: `=`, `+=`, `-=`, `*=`, `/=` and `%=`.
- Integer types `int8`, `int16`, `int32`, `int64`, `uint8`, `uint16`, `uint32`
  and `uint64`, with `int` as another name of `int32` and `uint` of `uint32`.
- Integer literal suffixes `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` and
  `u64`. A literal without a suffix is an `int`.
- The `bool` type with `true` and `false`, the logical operators `&&`, `||`
  and `!`, and the comparison operators `==`, `!=`, `<`, `<=`, `>` and `>=`.
  `&&` and `||` skip the right operand when the left one decides the result.
- Type aliases: `type Meters = int64;`.
- Explicit conversions with `as` between integer types and between integers
  and `bool`. Operations on different integer types are compile errors.
- `if`, `elif` and `else`.
- `while` loops, and `for` loops over the ranges `a..b` (without the end) and
  `a..=b` (with the end).
- Operands are evaluated from left to right.
- `break` and `continue`.
- The `print` statement, which prints a value and a line break.
- Run-time checks in debug builds (`-O0`): integer overflow, division by zero
  and conversions out of range stop the program with the position in the
  source, such as `main.belc:3:14: error: integer overflow`. Release builds
  wrap around on overflow and truncate on conversion.
- The `--runtime-lang` option and the `BELC_RUNTIME_LANG` variable, which
  choose the language (`en` or `ja`) of the errors a compiled program reports
  while it runs.

### Changed

- A program is now a list of functions and type aliases and starts at
  `fn main()`, which can also be `fn main() -> int` to return the exit code. A
  source file that is a single expression is no longer a program.
- An integer literal without a suffix is now a 32-bit `int` instead of a
  64-bit integer.
- The output is now written to `build/debug` and `build/release` instead of
  `target/debug` and `target/release`.
- `--lang` and `BELC_LANG` choose the language of the messages of the compiler
  only.

## [0.1.0] - 2026-12-28

### Added

- The `belc build` command, which compiles a `.belc` source file to C23 and
  then to an executable with Clang. The output is written to `target/debug`,
  or to `target/release` for optimized builds.
- Programs that are one integer expression, whose value is printed: decimal
  literals, `+`, `-`, `*`, `/`, `%`, unary `-` and parentheses on 64-bit signed
  integers.
- Compile errors for integer overflow and division by zero.
- The `--emit` option (`exe` or `c`), the `--release` and `-O`/`--opt-level`
  options, and the `--clang` option.
- Error messages and help in English and Japanese, chosen with `--lang` or the
  `BELC_LANG` variable.
