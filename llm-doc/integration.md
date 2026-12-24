# blackcube-php-compat — Integration

## Split

- Crate: `PhpNumber`, the six operations, `PhpValue`, `php_integer`, `php_floatval`, `php_float`, `php_natsort`, `PhpError`. Pure functions: no state, no input or output, no dependency.
- Caller: decides where a value has to be the one of PHP — what is stored, compared with a stored value, or written in a query or a name — and calls these functions there.

## Installation

```toml
[dependencies]
blackcube-php-compat = "1.0"
```

The crate ships `src/`, `tests/*.rs`, `tests/support/`, `docs/`, `llm-doc/`, `README.md`, `CHANGELOG.md`, `LICENSE.md` (`Cargo.toml:14`).

## Use

```rust
use blackcube_php_compat::{PhpError, PhpNumber, php_add, php_divide, php_float, php_integer, php_multiply};

fn left_bound(numerator: PhpNumber, denominator: PhpNumber) -> Result<f64, PhpError> {
    Ok(php_divide(numerator, denominator)?.to_float())
}

let segment = php_integer("12abc");                              // 12
let stored = php_float(1.6666666666666667).parse::<f64>();       // Ok(1.6666666666667)
```

A crate that exposes these values re-exports the types its API shows (`blackcube-hazeltree` re-exports `PhpNumber` and `PhpError`).

## Tests

- `cargo test`: `tests/php_arithmetic.rs` 10, `tests/php_number.rs` 7, `tests/php_natsort.rs` 6, `tests/php_float.rs` 5, `tests/php_floatval.rs` 3 — 31 tests on 2026-12-24. No database, no service, no mock.
- Measurements in `tests/support/`, taken on PHP 8.5 by the probes of `@blackcube/php-compat` and copied as they are, read by `include_str!`:
  - `php-arithmetic.json`: each operation on every pair of 39 values — 25 integers with the bounds of the 64 bits, 14 floats;
  - `php-number.json`: `[value, (string) (int) $value]` for 138 values, 133 scalars replayed, 5 lists and objects left out (a typed call does not take them);
  - `php-floatval.json`: `[value, (float) $value written with all its digits]` for 138 values, 133 scalars replayed;
  - `php-floats.json`: `[value, (string) (float) value]`, `precision = 14`.
- One measurement taken for this crate, on PHP 8.5.11 (`@blackcube/php-compat` has no `natsort`):
  - `php-natsort.json`: `natsort()` on every ordered pair of 77 values (5929 pairs) and on 11 lists (`arrays.md`).
- `serde_json` reads them with its feature `float_roundtrip` (`Cargo.toml:20`): the floats are written with all their digits and have to be read exactly.

CI (`.gitlab-ci.yml`): `cargo fmt --check`, `cargo clippy --all-features --all-targets -- -D warnings`, `cargo test --all-features` on `rust:1.99-slim-bookworm`, no service.

```bash
cargo test
cargo clippy --all-features --all-targets -- -D warnings
cargo fmt --check
```

A measurement is never edited to make a test pass.
