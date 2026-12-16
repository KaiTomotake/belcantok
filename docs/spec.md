# Belcantok Language Specification (0.1.0)

[English](./spec.md) | [日本語](./spec.ja.md)

Belcantok is a statically typed language (with type inference) that compiles to Lua 5.5. Version 0.1.0 supports only arithmetic and the `print` statement. This specification is a draft and may change.

## Lexical structure

Comments are C-style: line comments start with `//`, and block comments are written as `/* */`. As in Rust, block comments can be nested, so `/* a /* b */ c */` is a single comment. An unclosed block comment is a compile error.

An identifier is a string that matches `[a-zA-Z_][a-zA-Z0-9_]*` and is not a keyword. The keywords are `let`, `const`, `print`, `true`, and `false`.

Rust keywords (`fn`, `mut`, `if`, etc.) are not reserved and can be used as identifiers. Keywords are added only when a new feature needs them.

Lua keywords (`end`, `local`, `nil`, etc.) can also be used as identifiers unless they are Belcantok keywords. In the generated Lua, such identifiers are renamed so that they do not collide with Lua keywords, other user-defined names, or names used internally by the generated code.

However, `_` alone is not an identifier. It is reserved for future use, such as a wildcard. Identifiers may contain ASCII characters only.

Numeric literals have the same forms as in Rust.

| Form | Examples | Type |
| --- | --- | --- |
| Decimal integer | `42` `1_000` | `int` |
| Hexadecimal integer | `0xff` | `int` |
| Octal integer | `0o17` | `int` |
| Binary integer | `0b1010` | `int` |
| Floating-point | `3.14` `1.0e10` `1e10` | `float` |

- `_` is a digit separator. As in Rust, it can appear after a digit, right after `0x`, `0o`, or `0b`, right after the exponent `e` (or its sign, if any), and right before the decimal point. Consecutive and trailing `_` are also allowed (`0x_ff` `1e_10` `1e+_5` `1_.5` `1__0` `10_`). However, it cannot appear at the start of a literal or right after the decimal point, and the integer part, fractional part, exponent, and the part after a prefix must each contain at least one digit (`0x_` and `1e_` are errors).
- A literal that contains a decimal point or an exponent is a `float`.
- An integer literal whose value exceeds the maximum `int` value `9223372036854775807` is a compile error. As an exception, `9223372036854775808` is accepted as the minimum `int` value only when it directly follows unary `-` (same as Rust). This check is done during type checking.
- A floating-point literal whose value does not round to a finite `float` (e.g. `1e400`) is a compile error (same as Rust). A literal that is too small in magnitude (e.g. `1e-400`) is not an error and rounds to `0.0`. This check is done during type checking.
- Forms that omit the digits on either side of the decimal point, such as `.5` and `1.`, are not allowed.
- There are no type suffixes (such as `1i64` or `1.0f64`). The type of a literal is determined only by whether it contains a decimal point or an exponent.

The boolean literals are `true` and `false`.

## Types

| Type | Description | Lua representation |
| --- | --- | --- |
| `int` | 64-bit signed integer | integer |
| `float` | 64-bit floating-point number | float |
| `bool` | Boolean | boolean |

There are no implicit conversions between types. The type names `int`, `float`, and `bool` are not keywords.

## Statements

Statements are written directly at the top level of a file and are executed from top to bottom. No entry-point function like Rust's `fn main` is needed. In the generated Lua, statements are also placed directly at the top level of the chunk.

Each statement ends with `;`, and `;` cannot be omitted.

```
let x: int = 1;       // mutable variable
const y: float = 2.0; // immutable constant (Lua's <const>)
x = x + 1;            // assignment
x += 1;               // compound assignment
print x;              // output
x + 1;                // expression statement
```

- `let` declares a mutable variable, and `const` declares an immutable constant.
- As in Rust, the type annotation (`: type`) on `let` and `const` can be omitted. When omitted, the type is inferred from the initializer (`let x = 1;` is `int`). When written, it is a compile error if the type of the initializer does not match it.
- `let` and `const` require an initializer (`= expression`). A declaration without an initializer, such as `let x: int;`, is a compile error (unlike Rust).
- Redeclaring the same name (shadowing) is allowed.
- Each shadowing creates a new local variable in the generated Lua. Since Lua allows at most 200 live local variables in one function, it is a compile error when more than 200 local variables are live.
- Assigning to an undeclared variable is a compile error.
- Assigning to a name declared with `const` is a compile error.
- There are no global variables.
- Assignment `=` and compound assignment `+=` `-=` `*=` `/=` `%=` are statements and have no value.
- `print` is a temporary statement and is planned to be removed in a future version.

## Operators

Operators higher in the table bind more tightly.

| Precedence | Operators | Associativity |
| --- | --- | --- |
| 1 | Unary `-` `!` | Right |
| 2 | `*` `/` `%` | Left |
| 3 | `+` `-` | Left |
| 4 | `==` `!=` `<` `>` `<=` `>=` | None |
| 5 | `&&` | Left |
| 6 | `\|\|` | Left |

Comparison operators cannot be chained; `a < b < c` is a compile error.

Expressions can be grouped with parentheses `( )`. A parenthesized expression is treated as a single operand regardless of precedence, so `(1 + 2) * 3` is `9`. A parenthesized comparison is not a chain, so `(a < b) == c` is allowed.

| Operator | Operand types | Result type | Meaning |
| --- | --- | --- | --- |
| `+` `-` `*` | Two `int`s or two `float`s | Same type | |
| `/` | Two `int`s | `int` | Truncates toward zero (same as Rust) |
| `/` | Two `float`s | `float` | |
| `%` | Two `int`s or two `float`s | Same type | The remainder has the sign of the dividend (same as Rust) |
| Unary `-` | `int` or `float` | Same type | |
| `==` `!=` | Two values of the same type | `bool` | |
| `<` `>` `<=` `>=` | Two `int`s or two `float`s | `bool` | |
| `&&` `\|\|` | Two `bool`s | `bool` | Short-circuit evaluation |
| Unary `!` | `bool` | `bool` | Cannot be used on integers (it is a type error, not a bitwise NOT as in Rust) |

There are no bitwise operators (`&` `|` `^` `~` `<<` `>>`) and no unary `+`.

## Runtime errors

- When the divisor of `/` or `%` on two `int`s is 0, a runtime error occurs immediately.
- Division by zero on `float`s is not an error and returns `inf` or `nan` according to IEEE 754.
- When the result of an `int` operation (`+` `-` `*` `/` unary `-`) is out of the `int` range, a runtime error occurs immediately, regardless of how the program is built (it never wraps around like a Rust release build).
- The remainder (`%`) of the minimum `int` value divided by `-1` also causes a runtime error immediately (same as Rust).

However, when one of the `int` errors above is certain to occur in an expression whose value is known at compile time, it is a compile error instead of a runtime error (similar to Rust). An expression whose value is known at compile time is one that consists only of literals and `const`s initialized with such expressions. An expression that contains a `let` variable remains a runtime error even if its value is obvious.

```
print 1 / 0;                    // compile error
const m: int = 9223372036854775807;
print m + 1;                    // compile error
let z: int = 0;
print 1 / z;                    // runtime error
```

## Output format of print

`print` outputs a value followed by a newline. `int` and `bool` values are output as they are, and `float` values are output in the same format as Rust's `{:?}` (Debug).

- The value is output with the fewest digits that read back as the original value.
- When the absolute value is at least `1e-4` and less than `1e16` (or is 0), decimal notation is used, with `.0` added even when the fractional part is 0.
- Otherwise, exponential notation is used, without `.0` on the mantissa or `+` on the exponent.
- Infinities are `inf` and `-inf`, and NaN is `NaN` regardless of its sign.

| Value | Output |
| --- | --- |
| `42` | `42` |
| `true` | `true` |
| `1.0` | `1.0` |
| `0.1 + 0.2` | `0.30000000000000004` |
| `1e15` | `1000000000000000.0` |
| `1e16` | `1e16` |
| `0.0001` | `0.0001` |
| `2.5e-7` | `2.5e-7` |
| `-0.0` | `-0.0` |
| `1.0 / 0.0` | `inf` |
| `-1.0 / 0.0` | `-inf` |
| `0.0 / 0.0` | `NaN` |

Lua's `tostring` uses a different format (`1e+15`, `-nan`, etc.), so `float` values are passed through a formatting function in the generated Lua when output.
