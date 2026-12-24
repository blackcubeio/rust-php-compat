# blackcube-php-compat — LLM index

**Role:** what makes Rust give the values PHP gives, for the Blackcube crates that share a database or files with the PHP and the Node packages: the `int|float` of PHP (`PhpNumber`), its arithmetic with the change from integer to float past the 64 bits (`php_add`, `php_subtract`, `php_multiply`, `php_divide`, `php_intdiv`, `php_modulo`), its casts of a scalar (`PhpValue`) to an integer (`php_integer`) and to a float (`php_floatval`), a float written as PHP casts it to a string (`php_float`, 14 significant digits), the natural order of `natsort()` (`php_natsort`), and its errors (`PhpError`). Each function is measured against PHP 8.5. The Rust port of `@blackcube/php-compat`, limited to what the Rust crates call — plus `php_natsort`, which `@blackcube/php-compat` does not hold. No dependency, no feature, no state.

## Crate card

| | |
|---|---|
| Crate | `blackcube-php-compat` 1.1.0, edition 2024, `rust-version` 1.94 (`Cargo.toml:2-5`) |
| Exports | `src/lib.rs:22-26`: `PhpError`, `php_add`, `php_divide`, `php_intdiv`, `php_modulo`, `php_multiply`, `php_subtract`, `php_natsort`, `php_float`, `PhpNumber`, `PhpValue`, `php_floatval`, `php_integer` |
| Types | `PhpNumber` `Integer(i64)` / `Float(f64)` (`src/php_number.rs:9-12`), `PhpValue<'a>` `Null` / `Boolean` / `Integer` / `Float` / `String(&'a str)` (`:68-74`), `PhpError` `Arithmetic` / `DivisionByZero` / `Type` (`src/error.rs:8-16`) |
| Requires | nothing (`Cargo.toml:16`); `serde_json` with `float_roundtrip` for the tests (`:20`) |
| Used by | `blackcube-hazeltree` (the matrices and the bounds of a tree) |
| License | BSD-3-Clause |

## Rules

- A value that PHP also computes — and that is stored, compared or written — is computed with these functions, not with the operators of Rust: `i64` wraps or panics where PHP gives a float.
- `PhpNumber::Integer(1) != PhpNumber::Float(1.0)` (`===`); `PhpNumber == i64`, `<`, `>` against an `i64` compare as `==`, `<`, `>` of PHP (`src/php_number.rs:46-63`).
- An integer result stays an integer while it holds in 64 bits (`checked_add`, `checked_sub`, `checked_mul`); past them the operation is done again on floats (`src/php_arithmetic.rs:9-23`, `:81-113`).
- `php_divide` gives an integer only for two integers that divide exactly (`:29-51`).
- A float sent to a database or written in a name is written with `php_float` (`src/php_float.rs:29-73`): PHP sends the string of the float, 14 significant digits.
- An error has the name and the message of PHP (`PhpError::name()`, `message()`); never reword one.
- Names that PHP puts in order with `natsort()` are sorted with `php_natsort` (`src/php_array.rs:13-15`), not with `sort()` of Rust: byte by byte, `part10` comes before `part9`.
- A function is added here when a Rust crate needs it, transcribed from `@blackcube/php-compat` and proven on its measurement; nothing is written from the PHP manual. `php_natsort` is the one `@blackcube/php-compat` does not hold: transcribed from the C of PHP, proven on a measurement taken on PHP 8.5.11 (`arrays.md`).

## Parts

| File | Content | Read when |
|---|---|---|
| `numbers.md` | `PhpNumber`, the six operations, the two casts, `php_float`, `PhpError`: signatures, values, messages. | before computing or writing a number PHP also computes |
| `arrays.md` | `php_natsort`: signature, the comparison of `strnatcmp()` step by step, its proof. | before sorting names PHP sorts with `natsort()` |
| `integration.md` | Cargo, tests and their measurements, CI. | before plugging the crate in or running its tests |
| `extension.md` | How a function is added, what is not to change. | before adding a function |
