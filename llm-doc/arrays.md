# blackcube-php-compat — Arrays

File: `src/php_array.rs` (`phpNatsort` in `php-array.ts` of `@blackcube/php-compat`, since its 1.1.0) — both transcribed from `ext/standard/strnatcmp.c` of PHP, both proven on the same measurement (`php-natsort.spec.ts` on the Node side).

## `php_natsort` (`src/php_array.rs:13-15`)

`pub fn php_natsort<T: AsRef<[u8]>>(values: &mut [T])` — `natsort($values)`: sorts in place with `strnatcmp()` (`:18-24`, private), a stable sort.

| | |
|---|---|
| `T` | a string of PHP, bytes: `String`, `&str`, `Vec<u8>`, `&[u8]` |
| keys | `natsort()` keeps the key of each value; a slice has none, the values are moved |
| equal values | two values `strnatcmp()` gives `0` for stay in the order they came in (PHP sorts stably since 8.0) |
| case | told apart, as `strnatcmp()`; `natcasesort()` / `strnatcasecmp()` are not ported |

## The comparison (`compare`, `:40-114`)

Byte by byte, on the bytes of the two strings; past its end a string reads as the NUL of C (`byte_at`, `:27-29`).

| Step | Rule | Lines |
|---|---|---|
| empty | an empty string is before any other, equal to another empty one | `:18-24` |
| leading zeros | at the start of the strings only: a `0` followed by a digit is skipped | `:47-60` |
| whitespace | before each character, `isspace()` of C (space, `\t`, `\n`, `\v`, `\f`, `\r`) is skipped | `:62-69` |
| two digits | neither is `0`: right-aligned numbers, the longest run wins, then the first different digit (`compare_right`, `:118-143`); one is `0`: left-aligned fractions, the first different digit wins, then the shortest run (`compare_left`, `:146-168`) | `:71-90` |
| otherwise | the two bytes are compared; equal, the string that ends first is before | `:92-110` |

| Values | `natsort()` |
|---|---|
| `f.part10`, `f.part2`, `f.part1` | `f.part1`, `f.part2`, `f.part10` |
| `a1`, `a010`, `a01`, `a001` | `a001`, `a01`, `a010`, `a1` |
| `007` and `7`, `0.5` and `00.5`, `f.part 2` and `f.part2` | not told apart: the order they came in |
| `1 0`, `10` | `1 0`, `10` |
| `-10`, `-2`, `-1` | `-1`, `-2`, `-10`: a minus is a character |
| `a`, `Z`, `é`, `e` | `Z`, `a`, `e`, `é`: bytes |

## Proof (`tests/php_natsort.rs`, `tests/support/php-natsort.json`)

- Measured on PHP 8.5.11 (key `php` of the file); the same probe on PHP 8.2.34 gave the same values.
- `values`: 77 strings — empty, whitespace, a NUL, leading zeros, fractions, signs, case, bytes past ASCII, integers past the 64 bits, chunk names.
- `pairs`: one row per value, one character per value: `1` when `natsort([left, right])` puts the second first, `0` otherwise — 5929 pairs, all replayed through a slice of two.
- `lists`: 11 `[list, natsort(list)]` — an empty one, one value, chunk names, paths, zeros and whitespace, duplicates, 300 chunk names out of order, the 77 values in both directions.
- `strnatcmp()` orders consistently every string of up to 5 characters over two alphabets of 6 (space, `0`, `1`, `9`, `a`, `.`; tab, NUL, `0`, `5`, `-`, `b`): 9331 strings and 43529115 pairs each, measured on PHP 8.5.11, no pair against the sorted order. A stable sort then has one result, whatever its algorithm: the one of PHP is not transcribed.
