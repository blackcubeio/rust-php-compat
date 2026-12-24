# Documentation — blackcube-php-compat

The Blackcube packages exist in PHP, in Node and in Rust, and all read and write the same database and the same
files. A value computed on one side has to be the one the other sides compute: the bounds of a tree, a number read from
a column, a float written in a query. PHP has its own rules for them — an integer that becomes a float past the 64
bits, a string cast to the number it starts with, a float written with 14 significant digits — and Rust has others.

This crate holds the code that makes Rust give the values PHP gives, each function measured against PHP 8.5. It is the
Rust port of `@blackcube/php-compat`, for what the Rust crates call. No dependency.

## What this crate gives you

```
  in PHP                              here
  int|float                        →  PhpNumber            Integer(i64) or Float(f64)
  $a + $b, $a - $b, $a * $b        →  php_add, php_subtract, php_multiply      an integer, a float past the 64 bits
  $a / $b                          →  php_divide           an integer when exact, a float otherwise
  intdiv($a, $b), $a % $b          →  php_intdiv, php_modulo
  (int) $value                     →  php_integer
  (float) $value, floatval()       →  php_floatval
  (string) $float                  →  php_float            14 significant digits
  natsort($values)                 →  php_natsort          part10 after part9
  ArithmeticError, DivisionByZeroError, TypeError   →  PhpError, with the messages of PHP
```

## Contents

| File | Topic |
|---|---|
| [installation.md](installation.md) | Install, the tests and their measurements |
| [numbers.md](numbers.md) | `PhpNumber`, the arithmetic, the casts, a float written, the errors |
| [arrays.md](arrays.md) | `php_natsort`, the natural order |

## When to use what

| You want to… | Use |
|---|---|
| Compute as PHP computes, integers that may pass the 64 bits | `php_add`, `php_subtract`, `php_multiply`, `php_divide` on `PhpNumber` |
| Divide two integers as `intdiv()` and `%` do | `php_intdiv`, `php_modulo` |
| Read a string, a float, a boolean as `(int)` reads it | `php_integer` |
| Read a string as `(float)` reads it | `php_floatval` |
| Write a float as PHP writes it in a query or a file name | `php_float` |
| Put names in the order `natsort()` puts them in | `php_natsort` |
| Raise what PHP would raise | `PhpError` |

## Conventions

- **A function has the name of what it ports**, prefixed with `php_`: `php_intdiv` is `intdiv()`.
- **The values are the ones of PHP 8.5.** The tests replay its measurements; no value comes from a rule read in a
  manual.
- **An error is the one of PHP**, with its name (`name()`) and its message (`message()`).
- **Only what a Rust crate calls is here.** `@blackcube/php-compat` holds more (strings, JSON, comparisons, locale):
  a function is ported when a crate needs it. `php_natsort` is the one it does not hold yet: transcribed from PHP
  itself, with its own measurement ([arrays.md](arrays.md)).
