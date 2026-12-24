# Installation

## Cargo

```toml
[dependencies]
blackcube-php-compat = "1.1"
```

No dependency, no feature. Edition 2024, Rust 1.94.

```rust
use blackcube_php_compat::{PhpError, PhpNumber, php_add, php_divide, php_float, php_integer};
```

## Tests

```bash
cargo test
```

No database, no service: every case replays what PHP 8.5 gave for the same value, from the measurements of
`tests/support` — the ones of `@blackcube/php-compat`, copied as they are, and the one of `natsort()`, taken on
PHP 8.5.11 for this crate.

| Measurement | Replayed by | What PHP was asked |
|---|---|---|
| `tests/support/php-arithmetic.json` | `tests/php_arithmetic.rs` | each operation on every pair of 39 values: 25 integers with the bounds of the 64 bits, 14 floats |
| `tests/support/php-number.json` | `tests/php_number.rs` | `(int) $value` for 138 values; the 133 scalars are replayed, the 5 lists and objects have no place in a typed call |
| `tests/support/php-floatval.json` | `tests/php_floatval.rs` | `(float) $value` for 138 values, 133 scalars replayed as well |
| `tests/support/php-floats.json` | `tests/php_float.rs` | `(string) $float`, `precision = 14` |
| `tests/support/php-natsort.json` | `tests/php_natsort.rs` | `natsort()` on every ordered pair of 77 values (5929 pairs) and on 11 lists, one of 300 chunk names |

A measurement is never edited to make a test pass: a red test means the Rust no longer agrees with PHP.
