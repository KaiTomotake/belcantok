# Command-line reference

[日本語](cli.ja.md)

This page describes the command line of `belc`, the Belcantok compiler, as of
version 0.2.0.

```
belc [OPTIONS] <COMMAND>
```

Running `belc` without a command prints the help and exits with code 2.

## Options of every command

| Option | Meaning |
|---|---|
| `--lang <LANG>` | The language of the messages of the compiler: `en` (default) or `ja`. |
| `-h`, `--help` | Print help. |

## `belc build`

```
belc build [OPTIONS] <FILE>
```

Compiles the source file `<FILE>` to C23 and then, with Clang, to an
executable.

`<FILE>` must have the `.belc` extension (in lower case) and be encoded in
UTF-8. A byte order mark at the start of the file is ignored.

| Option | Meaning |
|---|---|
| `--emit <KIND>` | What to produce: `exe` for the C source and an executable (default), `c` for the C source only. Clang is not run for `c`. |
| `--release` | Optimize with `-O2`. Cannot be used with `-O`. |
| `-O <LEVEL>`, `--opt-level <LEVEL>` | The optimization level passed to Clang: `0` (default), `1`, `2`, `3`, `s` or `z`. |
| `--clang <PATH>` | The Clang executable to run instead of `clang`. |
| `--runtime-lang <LANG>` | The language of the errors the compiled program reports while it runs: `en` (default) or `ja`. |

An option cannot be given more than once.

### Debug and release builds

A build at level `0` is a debug build. A build at any other level, or with
`--release`, is a release build. The two differ in more than speed: see
[Run-time errors](language.md#run-time-errors) in the language reference.

### Output files

The output is written under the `build` directory of the current directory,
which is created when it does not exist. For `belc build main.belc`:

| Build | C source | Executable |
|---|---|---|
| Debug | `build/debug/main.c` | `build/debug/main` |
| Release | `build/release/main.c` | `build/release/main` |

On Windows the executable is named `main.exe`. The C source is kept after the
executable is built.

Clang is run as `clang -std=c23 -w -O<LEVEL> -o <executable> <C source>`.

## Environment variables

| Variable | Meaning |
|---|---|
| `BELC_LANG` | The language of the messages of the compiler, used when `--lang` is not given. |
| `BELC_RUNTIME_LANG` | The language of the run-time errors, used when `--runtime-lang` is not given. |

An unknown language is an error in an option and is ignored in an environment
variable, where English is used instead. The environment variable `CC` is not
used.

## Messages

Compile errors are written to the standard error output with the position in
the source and the line it refers to:

```
error: undefined variable `y`
 --> bad.belc:3:11
  |
3 |     print y;
  |           ^
```

All errors found in a file are reported, in the order of their positions.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The build succeeded, or help was requested with `--help`. |
| 1 | The build failed: the source has errors, a file could not be read or written, or Clang could not be run or failed. |
| 2 | The command line is invalid. |
