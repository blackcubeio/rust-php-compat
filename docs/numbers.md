# Numbers

## PhpNumber

A number of PHP is `int|float`: an integer of 64 bits, or a float. `PhpNumber` is that pair.

```rust
use blackcube_php_compat::PhpNumber;

let integer = PhpNumber::Integer(1);
let float = PhpNumber::from(1.0);       // PhpNumber::Float(1.0); from an i64, PhpNumber::Integer

integer == float;                       // false: equal as === tells it, the same type and the same value
float == 1;                             // true: against an integer, as == tells it
float < 2;                              // true: < and > against an integer, as PHP compares them
integer.is_integer();                   // true, as is_int()
integer.to_float();                     // 1.0, as (float) $number
```

## Arithmetic

Two integers give an integer while the result holds in 64 bits, and a float past them; a float on either side gives a
float. Rust would wrap around or panic where PHP changes type.

```rust
use blackcube_php_compat::{php_add, php_divide, php_intdiv, php_modulo, php_multiply, php_subtract};

php_add(i64::MAX, 1);                       // PhpNumber::Float(9223372036854775808.0): past the 64 bits
php_multiply(3037000499, 3037000499);       // PhpNumber::Integer(9223372030926249001): within them
php_subtract(1, 2.5);                       // PhpNumber::Float(-1.5)
php_divide(6, 3)?;                          // PhpNumber::Integer(2): the division is exact
php_divide(1, 3)?;                          // PhpNumber::Float(0.3333333333333333)
php_intdiv(7, 2)?;                          // 3
php_modulo(-7, 3)?;                         // -1: the sign of the dividend
```

| Function | In PHP | Gives | Refuses |
|---|---|---|---|
| `php_add(left, right)` | `$left + $right` | `PhpNumber` | — |
| `php_subtract(left, right)` | `$left - $right` | `PhpNumber` | — |
| `php_multiply(left, right)` | `$left * $right` | `PhpNumber` | — |
| `php_divide(left, right)` | `$left / $right` | `PhpNumber`: an integer when two integers divide exactly, a float otherwise | a divisor that is zero, integer or float: `DivisionByZeroError`, `Division by zero` |
| `php_intdiv(left, right)` | `intdiv($left, $right)` | `i64` | zero: `DivisionByZeroError`, `Division by zero`; the smallest integer by `-1`: `ArithmeticError`, `Division of PHP_INT_MIN by -1 is not an integer` |
| `php_modulo(left, right)` | `$left % $right` | `i64` | zero: `DivisionByZeroError`, `Modulo by zero` |

The first four take an `i64`, an `f64` or a `PhpNumber` on each side; `php_intdiv` and `php_modulo` take two `i64`.

## Casts

```rust
use blackcube_php_compat::{php_floatval, php_integer};

php_integer("12abc");       // 12: the number the string starts with
php_integer(12.9);          // 12: a float loses its fraction
php_integer(true);          // 1
php_floatval("1e999");      // the infinite: no float holds it
php_floatval("abc");        // 0.0: the string starts with no number
```

| Function | In PHP | Reads |
|---|---|---|
| `php_integer(value)` | `(int) $value` | a float without its fraction, wrapped around the 64 bits past them, `0` for NaN and the infinite; the number a string starts with; `0` or `1` for a boolean; `0` for `null` |
| `php_floatval(value)` | `(float) $value`, `floatval()` | the number a string starts with, `0` when it starts with none, the infinite when no float holds it; `0` or `1` for a boolean; `0` for `null` |

`value` is a scalar of PHP, `PhpValue`: `Null`, `Boolean`, `Integer`, `Float`, `String` — given as a `bool`, an `i64`,
an `f64`, a `PhpNumber`, a `&str` or a `&String`. A list and an object are not among them.

## A float written

```rust
use blackcube_php_compat::php_float;

php_float(45.5);                    // "45.5"
php_float(1.0 / 3.0);               // "0.33333333333333"
php_float(1.6666666666666667);      // "1.6666666666667"
php_float(1e25);                    // "1.0E+25"
```

`php_float(value)` writes a float as PHP writes it when it casts it to a string: 14 significant digits, the trailing
zeros dropped, a whole number without a fraction, the exponent form outside of `1.0E-4 … 1.0E+14`; `NAN`, `INF`,
`-INF`, `-0`.

PHP sends a float to the database as that string: a bound of a tree computed `1.6666666666666667` is stored
`1.6666666666667`. A float written in a query, in the name of a derived file, is the same in PHP and in Rust only when
it is written this way.

## Errors

`PhpError` is what PHP raises: `Arithmetic` (`ArithmeticError`), `DivisionByZero` (`DivisionByZeroError`), `Type`
(`TypeError`). `name()` gives the name of the error in PHP, `message()` and `Display` its message, `is_arithmetic()`
whether PHP catches it as an `ArithmeticError` — one, or a `DivisionByZeroError`.

Rust has no `TypeError` at run time: a port raises `PhpError::Type` where PHP would, under `strict_types`, with the
message of PHP.
