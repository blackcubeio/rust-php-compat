# blackcube-php-compat — Numbers

Files: `src/php_number.rs` (`php-number.ts` of `@blackcube/php-compat`), `src/php_arithmetic.rs` (`php-arithmetic.ts`), `src/php_float.rs` (`php-float.ts`), `src/error.rs` (`php-compat.errors.ts`).

## `PhpNumber` (`src/php_number.rs:9-63`)

`pub enum PhpNumber { Integer(i64), Float(f64) }` — `Debug, Clone, Copy, PartialEq`.

| | |
|---|---|
| `From<i64>`, `From<f64>` | `Integer`, `Float` |
| `to_float(self) -> f64` | `(float) $number` |
| `is_integer(self) -> bool` | `is_int($number)` |
| `==` between two `PhpNumber` | `===`: same variant and same value; `Integer(1) != Float(1.0)` |
| `== i64` (`PartialEq<i64>`) | `==` of PHP: an integer by its value, a float against the float of the integer |
| `<`, `>` against an `i64` (`PartialOrd<i64>`) | `<`, `>` of PHP |

## Arithmetic (`src/php_arithmetic.rs`)

| Function | PHP | Result |
|---|---|---|
| `php_add(left, right) -> PhpNumber` | `$left + $right` | two integers: an integer, a float when the sum is past the 64 bits; a float on either side: a float |
| `php_subtract(left, right) -> PhpNumber` | `$left - $right` | the same |
| `php_multiply(left, right) -> PhpNumber` | `$left * $right` | the same |
| `php_divide(left, right) -> Result<PhpNumber, PhpError>` | `$left / $right` | two integers that divide exactly: an integer; otherwise a float; divisor zero (integer or float) → `DivisionByZero("Division by zero")` |
| `php_intdiv(left: i64, right: i64) -> Result<i64, PhpError>` | `intdiv()` | zero → `DivisionByZero("Division by zero")`; `i64::MIN` by `-1` → `Arithmetic("Division of PHP_INT_MIN by -1 is not an integer")` |
| `php_modulo(left: i64, right: i64) -> Result<i64, PhpError>` | `%` | the sign of the dividend; zero → `DivisionByZero("Modulo by zero")`; `i64::MIN % -1` is `0` |

`left`, `right` of the first four: `impl Into<PhpNumber>` (`i64`, `f64`, `PhpNumber`).

| Call | Result |
|---|---|
| `php_add(i64::MAX, 1)` | `Float(9223372036854775808.0)` |
| `php_multiply(3037000499, 3037000499)` | `Integer(9223372030926249001)` |
| `php_divide(6, 3)`, `php_divide(1, 3)` | `Ok(Integer(2))`, `Ok(Float(0.3333333333333333))` |

## Casts (`src/php_number.rs:283-304`)

`PhpValue<'a>`: `Null`, `Boolean(bool)`, `Integer(i64)`, `Float(f64)`, `String(&'a str)`; `From<bool>`, `From<i64>`, `From<f64>`, `From<PhpNumber>`, `From<&str>`, `From<&String>`. No list, no object.

| Function | PHP | Per variant |
|---|---|---|
| `php_integer(value) -> i64` | `(int) $value` | `Null` → `0`; `Boolean` → `0` / `1`; `Integer` → itself; `Float` → without its fraction, its 64 low bits past the 64 bits, `0` for NaN and the infinite (`float_integer`, `:247-276`); `String` → the number it starts with (`12abc` → `12`), `0` when it starts with none, the largest or the smallest integer when it is past the 64 bits |
| `php_floatval(value) -> f64` | `(float) $value`, `floatval()` | `Null` → `0.0`; `Boolean` → `0.0` / `1.0`; `Integer` → its float; `Float` → itself; `String` → the number it starts with, `0.0` when none, the infinite when no float holds it (`1e999`) |

`phpInteger` of `@blackcube/php-compat` gives a string (JavaScript holds no integer of 64 bits); `php_integer` gives the `i64`.

## `php_float` (`src/php_float.rs:29-73`)

`php_float(value: f64) -> String`: `(string) $float` with `precision = 14`.

| Value | Written |
|---|---|
| `45.5` | `45.5` |
| `1.0 / 3.0` | `0.33333333333333` |
| `1.6666666666666667` | `1.6666666666667` |
| `1e25` | `1.0E+25` |
| a whole number | without a fraction |
| NaN, the infinites | `NAN`, `INF`, `-INF` |
| `0.0`, `-0.0` | `0`, `-0` |

14 significant digits, rounded to the nearest and to the even digit when half way, trailing zeros dropped; the exponent form (`<d>.<digits>E±<n>`, `.0` when there is one digit) when the decimal point would be more than 3 zeros after `0.` or past the 14th digit (`:45`).

Parsing the result back (`php_float(v).parse::<f64>()`) gives the float PHP sends to a database: what `blackcube-hazeltree` stores and compares.

## `PhpError` (`src/error.rs`)

`pub enum PhpError { Arithmetic(String), DivisionByZero(String), Type(String) }` — `Debug, Clone, PartialEq, Eq`, `Display` (the message), `std::error::Error`.

| Method | Gives |
|---|---|
| `name()` | `ArithmeticError`, `DivisionByZeroError`, `TypeError` |
| `message()` | the message of PHP |
| `is_arithmetic()` | `true` for `Arithmetic` and `DivisionByZero` (PHP catches both as `ArithmeticError`) |

`Type` is raised by the ports where PHP raises a `TypeError` under `strict_types` (a float where an `int` is declared); no function of this crate raises it.
