## Labels

label-error = error

## Lexical errors

lex-unknown-token = unknown token `{ $text }`
lex-leading-zero = integer literal `{ $literal }` must not start with `0`

## Syntax errors

parse-expected-expression = expected an expression, found `{ $found }`
parse-expected-expression-eof = expected an expression, found the end of the input
parse-expected-closing-paren = expected `)`, found `{ $found }`
parse-expected-closing-paren-eof = expected `)`, found the end of the input
parse-unexpected-token = expected an operator or the end of the input, found `{ $found }`

## Semantic errors

sema-literal-out-of-range = integer literal `{ $literal }` is out of range for a 64-bit signed integer
sema-overflow = the result of `{ $op }` overflows a 64-bit signed integer
sema-division-by-zero = division by zero

## Command-line errors

cli-invalid-extension = `{ $path }` does not have the `.belc` extension
cli-read-failed = cannot read `{ $path }`: { $reason }
cli-invalid-utf8 = `{ $path }` is not valid UTF-8
cli-write-failed = cannot write `{ $path }`: { $reason }
cli-clang-not-found = cannot run Clang (`{ $clang }`): { $reason }
cli-clang-failed = Clang failed to compile `{ $path }`

## Command-line argument errors

cli-unknown-lang = unknown language `{ $lang }` (expected `en` or `ja`)
cli-arg-unknown = unknown argument `{ $arg }`
cli-arg-unknown-command = unknown command `{ $command }`
cli-arg-missing-value = `{ $arg }` requires a value
cli-arg-invalid-value = invalid value `{ $value }` for `{ $arg }`
cli-arg-repeated = `{ $arg }` cannot be used more than once
cli-arg-conflict = `{ $arg }` cannot be used with `{ $other }`
cli-arg-missing = missing required argument `{ $arg }`
cli-arg-missing-command = missing command
cli-arg-invalid = invalid arguments
cli-arg-hint = For more information, run `belc --help`.

## Command-line help

cli-about = The Belcantok compiler
cli-usage-heading = Usage:
cli-usage = belc [OPTIONS] <COMMAND>
cli-commands-heading = Commands
cli-arguments-heading = Arguments
cli-options-heading = Options
cli-build-about = Compile a source file
cli-build-usage = belc build [OPTIONS] <FILE>
cli-value-file = FILE
cli-value-kind = KIND
cli-value-level = LEVEL
cli-value-path = PATH
cli-value-lang = LANG
cli-arg-file = The source file to compile (`.belc`)
cli-opt-emit = What to produce: `exe` for an executable (default), `c` for the C source only
cli-opt-release = Optimize with `-O2` and write the output to `target/release`
cli-opt-opt-level = The optimization level: `0` (default), `1`, `2`, `3`, `s` or `z`
cli-opt-clang = The path of the Clang executable to use instead of `clang`
cli-opt-lang = The language of messages: `en` (default) or `ja`
cli-opt-help = Print help
