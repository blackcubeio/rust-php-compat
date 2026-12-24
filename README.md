# blackcube-php-compat

What makes Rust give the values PHP gives. The Blackcube packages exist in PHP, in Node and in Rust, and all read and
write the same database and the same files: the bounds of a tree, a number read from a column have to be the same on
every side. This crate holds the code that makes it so, each function measured against PHP 8.5. No dependency. The
Rust port of `@blackcube/php-compat`, for what the Rust crates call.

Documentation: [docs/](https://github.com/blackcubeio/rust-php-compat/blob/main/docs/index.md) for developers,
[llm-doc/](https://github.com/blackcubeio/rust-php-compat/blob/main/llm-doc/index.md) for LLMs — both shipped in
the crate as well.

## Installation

```toml
[dependencies]
blackcube-php-compat = "1.1"
```

## Usage

```rust
use blackcube_php_compat::{PhpNumber, php_add, php_divide, php_integer, php_multiply};

let sum = php_add(i64::MAX, 1);                    // PhpNumber::Float(9223372036854775808.0): past the 64 bits
let product = php_multiply(3037000499, 3037000499); // PhpNumber::Integer(9223372030926249001): within them
let quotient = php_divide(1, 3)?;                   // PhpNumber::Float(0.3333333333333333); 6 / 3 gives Integer(2)
let segment = php_integer("12abc");                 // 12, as (int) '12abc' in PHP
```

| Topic | |
|---|---|
| Numbers | `PhpNumber`, the `int\|float` of PHP: an integer of 64 bits or a float; compared to an integer with `==`, `<`, `>` as PHP compares them |
| Arithmetic | `php_add`, `php_subtract`, `php_multiply`, `php_divide`, `php_intdiv`, `php_modulo`: an integer while the result holds in 64 bits, a float past them |
| Casts | `PhpValue`, a scalar of PHP; `php_integer` (`(int) $value`), `php_floatval` (`(float) $value`) |
| Floats written | `php_float`, the string of a float (`(string) $float`): 14 significant digits, as PHP writes it in a query |
| Natural order | `php_natsort`: a list sorted as `natsort()` sorts it, `part10` after `part9` |
| Errors | `PhpError`: `ArithmeticError`, `DivisionByZeroError`, `TypeError`, with the messages of PHP |

## Related packages

| Package | |
|---|---|
| [`@blackcube/php-compat`](https://www.npmjs.com/package/@blackcube/php-compat) ([GitHub](https://github.com/blackcubeio/nodejs-php-compat)) | the same functions for Node — `natsort` aside, which it does not hold — and the ones Rust does not call yet |

## Tests

```bash
cargo test
```

Every case replays what PHP 8.5 gave for the same value, from the measurements of `tests/support` — the ones of
`@blackcube/php-compat`, copied as they are, and the one of `natsort()`, taken for this crate. No database, no service.

## License

BSD-3-Clause, see [LICENSE.md](LICENSE.md).
