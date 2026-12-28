## Labels

label-error = error

## Lexical errors

lex-unknown-token = unknown token `{ $text }`
lex-leading-zero = integer literal `{ $literal }` must not start with `0`
lex-invalid-suffix = unknown integer literal suffix `{ $suffix }` (expected `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` or `u64`)

## Syntax errors

parse-expected-item = expected `fn` or `type`, found `{ $found }`
parse-expected-token = expected `{ $expected }`, found `{ $found }`
parse-expected-token-eof = expected `{ $expected }`, found the end of the input
parse-expected-name = expected a name, found `{ $found }`
parse-expected-name-eof = expected a name, found the end of the input
parse-expected-type = expected a type, found `{ $found }`
parse-expected-type-eof = expected a type, found the end of the input
parse-expected-expression = expected an expression, found `{ $found }`
parse-expected-expression-eof = expected an expression, found the end of the input
parse-chained-comparison = comparison operators cannot be chained
parse-else-if = `else if` is not allowed; use `elif`
parse-invalid-assignment-target = the left side of `{ $op }` must be a variable

## Semantic errors

sema-literal-out-of-range = integer literal `{ $literal }` is out of range for `{ $type }`
sema-overflow = the result of `{ $op }` overflows `{ $type }`
sema-division-by-zero = division by zero
sema-conversion-out-of-range = the value `{ $value }` is out of range for `{ $type }`
sema-negative-unsigned = `-` cannot be applied to the unsigned type `{ $type }`
sema-invalid-operand = `{ $op }` cannot be applied to a value of type `{ $type }`
sema-operand-mismatch = the operands of `{ $op }` have different types: `{ $lhs }` and `{ $rhs }`
sema-type-mismatch = expected a value of type `{ $expected }`, found `{ $found }`
sema-void-value = this function call does not return a value
sema-undefined-variable = undefined variable `{ $name }`
sema-undefined-function = undefined function `{ $name }`
sema-undefined-type = undefined type `{ $name }`
sema-function-as-value = `{ $name }` is a function, not a variable
sema-not-a-function = `{ $name }` is a variable, not a function
sema-wrong-argument-count = wrong number of arguments for `{ $name }`: expected { $expected }, found { $found }
sema-condition-not-bool = a condition must be of type `bool`, found `{ $found }`
sema-range-not-integer = the bounds of a range must be integers, found `{ $found }`
sema-range-mismatch = the bounds of a range have different types: `{ $start }` and `{ $end }`
sema-outside-loop = `{ $keyword }` can only be used inside a loop
sema-return-value-unexpected = this function does not return a value
sema-return-value-missing = `return` must be followed by a value of type `{ $type }`
sema-missing-return = function `{ $name }` must return a value of type `{ $type }` on every path
sema-duplicate-function = function `{ $name }` is defined more than once
sema-duplicate-type = type `{ $name }` is defined more than once
sema-duplicate-parameter = parameter `{ $name }` is defined more than once
sema-type-cycle = the definition of type `{ $name }` refers to itself
sema-missing-main = the program has no `main` function
sema-main-parameters = `main` must not have parameters
sema-main-return-type = `main` must return `int` or nothing, found `{ $found }`

## Errors reported by compiled programs

runtime-overflow = integer overflow
runtime-division-by-zero = division by zero
runtime-conversion = the value is out of range for the type it is converted to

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
cli-opt-release = Optimize with `-O2` and write the output to `build/release`
cli-opt-opt-level = The optimization level: `0` (default), `1`, `2`, `3`, `s` or `z`
cli-opt-clang = The path of the Clang executable to use instead of `clang`
cli-opt-runtime-lang = The language of the errors the compiled program reports while it runs: `en` (default) or `ja`
cli-opt-lang = The language of the messages of the compiler: `en` (default) or `ja`
cli-opt-help = Print help
