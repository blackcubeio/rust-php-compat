# Arrays

## The natural order

`php_natsort(values)` sorts a list as `natsort()` of PHP sorts it: a run of digits counts as a number, and `part10`
comes after `part9`. Rust sorts byte by byte, `part10` before `part9`.

```rust
use blackcube_php_compat::php_natsort;

let mut chunks = vec!["f.part10", "f.part2", "f.part1"];
php_natsort(&mut chunks);               // ["f.part1", "f.part2", "f.part10"]

let mut names = vec!["a1", "a010", "a01", "a001"];
php_natsort(&mut names);                // ["a001", "a01", "a010", "a1"]: a zero in front makes a fraction
```

| What PHP does | Example |
|---|---|
| a run of digits is a number: the longest wins, then the greatest | `f.part2` before `f.part10` |
| a run that starts with a zero is a fraction: the first different digit wins | `a001`, `a01`, `a010`, `a1` |
| the zeros a string starts with are skipped | `007` and `7` are not told apart, `0.5` and `00.5` neither |
| the whitespace before a character is skipped | `f.part 2` and `f.part2` are not told apart; `1 0` is before `10` |
| a minus is a character, not a sign | `-1`, `-2`, `-10` |
| the rest is compared byte by byte, upper case before lower case | `Z` before `a`, `e` before `é` |
| values the order does not tell apart stay in the order they came in | `["f.part 2", "f.part2"]` stays as it is |

`values` is a slice of strings of PHP — bytes: `String`, `&str`, `Vec<u8>`, `&[u8]`. `natsort()` keeps the key of each
value; a slice has no key, the values are moved.

It is the comparison of `strnatcmp()`: the order that tells upper case from lower case. `natcasesort()` is not ported.

`php_natsort` is transcribed from `ext/standard/strnatcmp.c` of PHP and proven on a measurement taken on PHP 8.5.11
(`tests/support/php-natsort.json`). `phpNatsort` of `@blackcube/php-compat` (1.1.0) replays the same measurement.
