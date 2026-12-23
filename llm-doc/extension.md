# blackcube-php-compat — Extension

The crate grows by need: a function of `@blackcube/php-compat` is ported when a Rust crate calls it. It is not
configured and has nothing to implement.

## Adding a function

In this order:

1. The function exists in `@blackcube/php-compat` (`src/*.ts`) with its measurement (`tests/support/*.json`, taken on
   PHP by its probes). If it does not, it is added there first: the measurement comes from PHP, never from a rule read
   in a manual.
2. Copy the measurement into `tests/support/` as it is.
3. Transcribe the function in `src/`, in the file of its TypeScript file (`php-number.ts` → `php_number.rs`), under
   its name in snake_case with the prefix `php_` (`phpIntdiv` → `php_intdiv`); export it from `src/lib.rs`.
4. Write the test in `tests/`, under the names of the cases of its `.spec.ts`: it replays every row of the
   measurement.
5. `cargo test`, `cargo clippy --all-features --all-targets -- -D warnings`, `cargo fmt`.
6. Document it in `docs/numbers.md` (or a new page for a new topic), in `llm-doc/`, in the tables of `README.md` and
   in `CHANGELOG.md`.

Where Rust has a type JavaScript lacks, the port takes it: `php_integer` gives an `i64` where `phpInteger` gives a
string. Where PHP raises a `TypeError` that the types of Rust already exclude, nothing is raised.

Conventions of the existing code to copy: explicit comparisons (`== true`, `== false`, `bool_comparison` allowed in
`Cargo.toml`), `match` on a boolean for a value, one result per function, full names, errors as an `enum` with
`Display` written by hand, private modules re-exported from `lib.rs`, a `//!` header in each file that names the
TypeScript file it comes from, English doc comments that state the rule of PHP.

## Not extensible

| Element | Reason |
|---|---|
| the values | the ones PHP 8.5 gives; another value breaks what is shared with the PHP and the Node packages |
| the 14 significant digits of `php_float` | the default `precision` of PHP, the one its packages run with |
| the names and the messages of the errors | the ones of PHP |
| dependencies | none: the crate is under every other Blackcube crate |
