# Language reference

[日本語](language.ja.md)

This page describes the Belcantok language as of version 0.2.0.

## Source files

A source file is UTF-8 text with the `.belc` extension. Spaces, tabs and line
breaks separate tokens and have no other meaning. The language has no
comments yet.

A program is a list of [functions](#functions) and
[type aliases](#type-aliases), in any order. It starts at the function `main`.

```
fn main() {
    print 42;
}
```

## Names and keywords

A name starts with an ASCII letter or `_` and continues with ASCII letters,
digits and `_`.

The following words are keywords and cannot be used as names:

```
as  bool  break  continue  elif  else  false  fn  for  if  in  let  print
return  true  type  while
int  int8  int16  int32  int64  uint  uint8  uint16  uint32  uint64
```

## Types

| Type | Values |
|---|---|
| `int8`, `int16`, `int32`, `int64` | Signed integers of 8, 16, 32 and 64 bits. |
| `uint8`, `uint16`, `uint32`, `uint64` | Unsigned integers of 8, 16, 32 and 64 bits. |
| `int` | Another name of `int32`. |
| `uint` | Another name of `uint32`. |
| `bool` | `true` and `false`. |

### Type aliases

`type` gives a type another name. The alias and the type it names are the
same type.

```
type Meters = int64;
```

Aliases are defined at the top level only. An alias can refer to an alias
defined later in the file, but not to itself. Types and functions have
separate names, so a type and a function can share a name.

## Literals

An integer literal is a decimal number. Without a suffix it is an `int`. A
suffix gives it another type:

| Suffix | `i8` | `i16` | `i32` | `i64` | `u8` | `u16` | `u32` | `u64` |
|---|---|---|---|---|---|---|---|---|
| Type | `int8` | `int16` | `int32` | `int64` | `uint8` | `uint16` | `uint32` | `uint64` |

```
let a = 1;
let b = 1i64;
let c = 255u8;
```

Here `a` is an `int`, `b` an `int64` and `c` a `uint8`.

A literal must not start with `0` unless it is `0` itself, and it must fit its
type. A `-` directly in front of a literal is part of that check, so `-128i8`
is valid while `-(128i8)` is an error.

The `bool` literals are `true` and `false`.

## Expressions

Operators, from the highest precedence to the lowest:

| Operators | Meaning | Operands |
|---|---|---|
| `-x`, `!x` | Negation, logical not | `-`: signed integer. `!`: `bool`. |
| `x as T` | Conversion | See [Conversions](#conversions). |
| `*`, `/`, `%` | Multiplication, division, remainder | Two integers of the same type. |
| `+`, `-` | Addition, subtraction | Two integers of the same type. |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Comparison | Two integers of the same type. `==` and `!=` also accept two `bool` values. |
| `&&` | Logical and | Two `bool` values. |
| <code>&#124;&#124;</code> | Logical or | Two `bool` values. |

- Binary arithmetic and logical operators group from left to right.
  Comparison operators cannot be chained: `a < b < c` is an error.
- The two operands of an arithmetic or comparison operator must have the same
  type. There are no implicit conversions; convert one side with `as`.
- Division rounds toward zero, and the remainder has the sign of the left
  operand: `-7 / 2` is `-3` and `-7 % 2` is `-1`.
- `&&` and `||` do not evaluate their right operand when the left one decides
  the result.
- Operands and arguments are evaluated from left to right.
- Parentheses group an expression.
- An expression made of literals only is checked while compiling: overflow,
  division by zero and out-of-range conversions in it are compile errors.

### Conversions

`x as T` converts between integer types and between integers and `bool`.

- Integer to integer keeps the value. A value that does not fit the new type
  is a [run-time error](#run-time-errors).
- `bool` to integer gives `1` for `true` and `0` for `false`.
- Integer to `bool` gives `false` for `0` and `true` for any other value.

### Function calls

`name(arguments)` calls a function. The number and the types of the arguments
must match the parameters. A call of a function without a return type has no
value and can only be used as a statement.

## Statements

Statements appear in the body of a function. A body, and the body of `if`,
`while` and `for`, is a block: statements between `{` and `}`. The braces are
required.

### Variables

```
let x = 1;
let y: int64 = 2i64;
```

`let` declares a variable. The initial value is required. The type can be
left out, in which case it is the type of the initial value. Every variable
can be assigned to.

A variable is visible from its declaration to the end of the block it is
declared in. A name can be declared again, in an inner block or in the same
one; the new variable hides the old one and may have another type. A variable
also hides a function of the same name. There are no variables at the top
level.

### Assignment

```
x = 2;
x += 1;
```

The assignment operators are `=`, `+=`, `-=`, `*=`, `/=` and `%=`. The left
side must be a variable, and the value must have the type of the variable.
Assignment is a statement, not an expression.

### `print`

```
print x + 1;
```

`print` writes the value of one expression and a line break to the standard
output. Integers are written in decimal and `bool` values as `true` or
`false`.

### `if`

```
if n < 0 {
    print -1;
} elif n == 0 {
    print 0;
} else {
    print 1;
}
```

The condition must be a `bool` and is written without parentheses. `elif` and
`else` are optional. `else if` is not allowed; use `elif`.

### `while`

```
while n > 0 {
    n -= 1;
}
```

The body is run for as long as the condition, a `bool`, is `true`.

### `for`

```
for i in 0..10 {
    print i;
}
```

`for` runs its body once for each integer of a range. `a..b` goes from `a` up
to, but not including, `b`. `a..=b` includes `b`. The two bounds must have the
same integer type, which is also the type of the loop variable, and are
evaluated once before the loop starts. A range whose start is greater than its
end is empty. Ranges exist only in `for`.

The loop variable can be assigned to in the body, which changes where the
next round continues.

### `break` and `continue`

`break;` leaves the innermost loop. `continue;` goes on with its next round.
Both are errors outside a loop.

### `return`

`return value;` leaves a function with a value. `return;` leaves a function
without a return type.

### Expression statements

Any expression followed by `;` is a statement. This is how a function without
a return type is called: `greet();`.

## Functions

```
fn add(a: int, b: int) -> int {
    return a + b;
}

fn report(value: int) {
    print value;
}
```

- The types of the parameters are required. A function without `->` returns
  nothing.
- A function with a return type must reach a `return` on every path. A loop
  is treated as one that can end, so a `return` after `while true { ... }` is
  still required.
- Functions can be called before their definition and can call themselves.
- Parameters are variables and can be assigned to.
- Functions are defined at the top level only. Two functions cannot share a
  name, and a comma after the last parameter or argument is not allowed.

### `main`

Every program has a `main` function without parameters. It is written as
`fn main()` or as `fn main() -> int`. With `-> int`, the returned value is
the exit code of the program. Without it, the exit code is 0.

## Run-time errors

What happens when an operation has no correct result depends on the kind of
build (see the [command-line reference](cli.md#debug-and-release-builds)):

| Operation | Debug build | Release build |
|---|---|---|
| The result of `+`, `-`, `*`, `/`, `%` or unary `-` does not fit the type | Error | The result wraps around (two's complement). |
| Division or remainder by zero | Error | Undefined behavior. |
| `as` to an integer type that cannot hold the value | Error | The value is truncated to the bits of the new type. |

This applies to signed and unsigned integers alike. In a release build, the
smallest value of a signed type divided by `-1` is that smallest value, and
its remainder is `0`.

On an error, the program writes the position in the source and the kind of
the error to the standard error output and stops abnormally with `abort`:

```
main.belc:3:5: error: integer overflow
```

The language of this message is chosen when the program is compiled, with
`--runtime-lang` or `BELC_RUNTIME_LANG`.
