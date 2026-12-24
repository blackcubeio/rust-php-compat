//! WHAT MAKES RUST GIVE THE VALUES PHP GIVES — the port of `@blackcube/php-compat`. The Blackcube packages exist in
//! PHP, in Node and in Rust, and all read and write the same database and the same files: the bounds of a tree, a
//! number read from a column have to be the same on every side. This crate holds the code that makes it so, each
//! function measured against PHP 8.5:
//!   - [`PhpNumber`], the `int|float` of PHP, and its arithmetic ([`php_add`], [`php_subtract`], [`php_multiply`],
//!     [`php_divide`], [`php_intdiv`], [`php_modulo`]): an integer while the result holds in 64 bits, a float past
//!     them;
//!   - the casts of a scalar ([`PhpValue`]) to an integer ([`php_integer`]) and to a float ([`php_floatval`]);
//!   - a float written as PHP writes it ([`php_float`]), 14 significant digits;
//!   - the natural order of PHP ([`php_natsort`]), `part10` after `part9` — the one function `@blackcube/php-compat`
//!     does not hold, transcribed from PHP itself;
//!   - the errors of PHP ([`PhpError`]), under its names and with its messages.
//!
//! No dependency.

mod error;
mod php_arithmetic;
mod php_array;
mod php_float;
mod php_number;

pub use error::PhpError;
pub use php_arithmetic::{php_add, php_divide, php_intdiv, php_modulo, php_multiply, php_subtract};
pub use php_array::php_natsort;
pub use php_float::php_float;
pub use php_number::{PhpNumber, PhpValue, php_floatval, php_integer};
