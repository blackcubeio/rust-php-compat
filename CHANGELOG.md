# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

- Docs: `@blackcube/php-compat` holds `phpNatsort` since its 1.1.0, proven on the same measurement; the sentences
  that said it did not are corrected.

## [1.1.0] - 2026-12-24

- Natural order: `php_natsort`, a list sorted as `natsort()` of PHP sorts it — transcribed from `strnatcmp.c` of PHP,
  tested against a measurement taken on PHP 8.5.11 (`tests/support/php-natsort.json`): `@blackcube/php-compat` does
  not hold it.

## [1.0.0] - 2026-12-23

Initial release.

- Numbers: `PhpNumber`, the `int|float` of PHP — an integer of 64 bits or a float, equal as `===` tells it, compared
  to an integer as `==`, `<` and `>` tell it.
- The arithmetic of PHP on them: `php_add`, `php_subtract`, `php_multiply`, `php_divide`, `php_intdiv`, `php_modulo`.
- Casts: `PhpValue`, a scalar of PHP; `php_integer` (`(int) $value`), `php_floatval` (`(float) $value`).
- Floats written: `php_float`, the string of a float (`(string) $float`), 14 significant digits.
- Errors: `PhpError` — `ArithmeticError`, `DivisionByZeroError`, `TypeError` — with the messages of PHP.
- Tested against what PHP 8.5 gives, from the measurements of `@blackcube/php-compat` in `tests/support`. No
  dependency.
