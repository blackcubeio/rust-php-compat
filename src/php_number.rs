//! The numbers of PHP and its casts — `php-number.ts` of `@blackcube/php-compat`: a number is an integer of 64 bits
//! or a float, and `(int) $value`, `(float) $value` read a scalar as PHP reads it.

use std::cmp::Ordering;

/// A number of PHP, `int|float`: an integer of 64 bits or a float. Two numbers are equal as `===` tells it: the same
/// type and the same value, `1` is not `1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhpNumber {
    Integer(i64),
    Float(f64),
}

impl PhpNumber {
    /// The number as a float, as `(float) $number` gives it.
    pub fn to_float(self) -> f64 {
        match self {
            PhpNumber::Integer(integer) => integer as f64,
            PhpNumber::Float(float) => float,
        }
    }

    /// Whether PHP holds the number in an integer, as `is_int()` tells it.
    pub fn is_integer(self) -> bool {
        match self {
            PhpNumber::Integer(_) => true,
            PhpNumber::Float(_) => false,
        }
    }
}

impl From<i64> for PhpNumber {
    fn from(integer: i64) -> PhpNumber {
        PhpNumber::Integer(integer)
    }
}

impl From<f64> for PhpNumber {
    fn from(float: f64) -> PhpNumber {
        PhpNumber::Float(float)
    }
}

/// A number against an integer, as `==` tells it in PHP: an integer by its value, a float by the float of the
/// integer.
impl PartialEq<i64> for PhpNumber {
    fn eq(&self, other: &i64) -> bool {
        match self {
            PhpNumber::Integer(integer) => integer == other,
            PhpNumber::Float(float) => *float == *other as f64,
        }
    }
}

/// A number against an integer, as `<` and `>` tell it in PHP.
impl PartialOrd<i64> for PhpNumber {
    fn partial_cmp(&self, other: &i64) -> Option<Ordering> {
        match self {
            PhpNumber::Integer(integer) => integer.partial_cmp(other),
            PhpNumber::Float(float) => float.partial_cmp(&(*other as f64)),
        }
    }
}

/// A scalar of PHP, what a cast reads: `null`, a boolean, an integer, a float or a string. A list and an object have
/// no place in a typed call: they are not among them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhpValue<'a> {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(&'a str),
}

impl From<bool> for PhpValue<'_> {
    fn from(boolean: bool) -> Self {
        PhpValue::Boolean(boolean)
    }
}

impl From<i64> for PhpValue<'_> {
    fn from(integer: i64) -> Self {
        PhpValue::Integer(integer)
    }
}

impl From<f64> for PhpValue<'_> {
    fn from(float: f64) -> Self {
        PhpValue::Float(float)
    }
}

impl From<PhpNumber> for PhpValue<'_> {
    fn from(number: PhpNumber) -> Self {
        match number {
            PhpNumber::Integer(integer) => PhpValue::Integer(integer),
            PhpNumber::Float(float) => PhpValue::Float(float),
        }
    }
}

impl<'a> From<&'a str> for PhpValue<'a> {
    fn from(string: &'a str) -> Self {
        PhpValue::String(string)
    }
}

impl<'a> From<&'a String> for PhpValue<'a> {
    fn from(string: &'a String) -> Self {
        PhpValue::String(string)
    }
}

/// The first value past the integers of PHP: 2^63.
const INTEGER_LIMIT: f64 = 9_223_372_036_854_775_808.0;

/// The number a string starts with, as PHP reads it when it casts the string: `12abc`, ` 12`, `1e3abc`. Its sign, its
/// digits and its exponent.
struct LeadingNumber<'a> {
    sign: &'a str,
    digits: &'a str,
    exponent: &'a str,
}

impl LeadingNumber<'_> {
    /// Whether the number is written as an integer: no fraction, no exponent.
    fn is_whole(&self) -> bool {
        self.digits.contains('.') == false && self.exponent.is_empty() == true
    }

    /// The number read as a float, the infinite when no float holds it (`1e999`).
    fn to_float(&self) -> f64 {
        format!("{}{}{}", self.sign, self.digits, self.exponent)
            .parse::<f64>()
            .unwrap_or(0.0)
    }
}

/// The space PHP skips before a number: space, tab, line feed, carriage return, vertical tab, form feed.
fn is_leading_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// Where the digits that start at this position end.
fn digits_end(bytes: &[u8], start: usize) -> usize {
    let mut end = start;

    while end < bytes.len() && bytes[end].is_ascii_digit() == true {
        end += 1;
    }

    end
}

/// The number a string starts with: spaces, a sign, digits with or without a fraction (`12`, `12.`, `12.5`, `.5`),
/// an exponent when digits follow it (`1e3`, not `1e`). `None` when the string starts with no number.
fn leading_number(value: &str) -> Option<LeadingNumber<'_>> {
    let bytes = value.as_bytes();
    let mut sign_start = 0;

    while sign_start < bytes.len() && is_leading_space(bytes[sign_start]) == true {
        sign_start += 1;
    }

    let has_sign = sign_start < bytes.len() && (bytes[sign_start] == b'+' || bytes[sign_start] == b'-');
    let digits_start = match has_sign {
        true => sign_start + 1,
        false => sign_start,
    };
    let whole_end = digits_end(bytes, digits_start);
    let has_point = whole_end < bytes.len() && bytes[whole_end] == b'.';
    let fraction_end = match has_point {
        true => digits_end(bytes, whole_end + 1),
        false => whole_end,
    };
    let has_whole = whole_end > digits_start;
    let has_fraction = has_point == true && fraction_end > whole_end + 1;
    let number_end = match (has_whole, has_point) {
        (true, true) => Some(fraction_end),
        (true, false) => Some(whole_end),
        (false, _) if has_fraction == true => Some(fraction_end),
        (false, _) => None,
    };

    number_end.map(|number_end| {
        let has_mark = number_end < bytes.len() && (bytes[number_end] == b'e' || bytes[number_end] == b'E');
        let mark_end = number_end + 1;
        let has_exponent_sign =
            has_mark == true && mark_end < bytes.len() && (bytes[mark_end] == b'+' || bytes[mark_end] == b'-');
        let exponent_digits_start = match has_exponent_sign {
            true => mark_end + 1,
            false => mark_end,
        };
        let exponent_digits_end = match has_mark {
            true => digits_end(bytes, exponent_digits_start),
            false => exponent_digits_start,
        };
        let exponent_end = match has_mark == true && exponent_digits_end > exponent_digits_start {
            true => exponent_digits_end,
            false => number_end,
        };

        LeadingNumber {
            sign: &value[sign_start..digits_start],
            digits: &value[digits_start..number_end],
            exponent: &value[number_end..exponent_end],
        }
    })
}

/// The integer a string starts with, as `(int) $string` gives it: its digits when it is written as an integer of
/// 64 bits; otherwise the float it is read as, without its fraction, the largest or the smallest integer past the
/// 64 bits; `0` when it starts with no number, or with a number no float can hold (`1e999`).
fn leading_integer(value: &str) -> i64 {
    match leading_number(value) {
        Some(leading) => {
            let whole = match leading.is_whole() {
                true => format!("{}{}", leading.sign, leading.digits).parse::<i64>().ok(),
                false => None,
            };

            match whole {
                Some(integer) => integer,
                None => {
                    let float = leading.to_float();

                    if float.is_finite() == false {
                        0
                    } else if float >= INTEGER_LIMIT {
                        i64::MAX
                    } else if float < -INTEGER_LIMIT {
                        i64::MIN
                    } else {
                        float.trunc() as i64
                    }
                }
            }
        }
        None => 0,
    }
}

/// The integer of a float, as `(int) $float` gives it: the float without its fraction and, past the 64 bits, wrapped
/// around them; `0` for NaN and the infinite. A float is a whole number times a power of two: its 64 low bits are
/// read from them, exactly.
fn float_integer(value: f64) -> i64 {
    match value.is_finite() {
        true => {
            let bits = value.to_bits();
            let biased_exponent = ((bits >> 52) & 0x7ff) as i32;
            let fraction = bits & 0x000f_ffff_ffff_ffff;
            let mantissa = match biased_exponent {
                0 => fraction,
                _ => fraction | 0x0010_0000_0000_0000,
            };
            let exponent = match biased_exponent {
                0 => -1074,
                _ => biased_exponent - 1075,
            };
            let magnitude = if exponent >= 64 || exponent <= -64 {
                0
            } else if exponent >= 0 {
                mantissa << exponent
            } else {
                mantissa >> -exponent
            };

            match value < 0.0 {
                true => (magnitude as i64).wrapping_neg(),
                false => magnitude as i64,
            }
        }
        false => 0,
    }
}

/// A value cast to an integer, as `(int) $value` does: a float loses its fraction and, past the 64 bits, wraps around
/// them; a string gives the number it starts with; a boolean gives `0` or `1`; `null` gives `0`.
///
/// `phpInteger` of `@blackcube/php-compat` writes the integer, JavaScript holding none of 64 bits: here it is the
/// integer itself.
pub fn php_integer<'a>(value: impl Into<PhpValue<'a>>) -> i64 {
    match value.into() {
        PhpValue::Null => 0,
        PhpValue::Boolean(boolean) => i64::from(boolean),
        PhpValue::Integer(integer) => integer,
        PhpValue::Float(float) => float_integer(float),
        PhpValue::String(string) => leading_integer(string),
    }
}

/// A value cast to a float, as `(float) $value` and `floatval()` do: a string gives the number it starts with, `0`
/// when it starts with none, the infinite when no float holds it (`1e999`); a boolean gives `0` or `1`; `null` gives
/// `0`.
pub fn php_floatval<'a>(value: impl Into<PhpValue<'a>>) -> f64 {
    match value.into() {
        PhpValue::Null => 0.0,
        PhpValue::Boolean(boolean) => f64::from(u8::from(boolean)),
        PhpValue::Integer(integer) => integer as f64,
        PhpValue::Float(float) => float,
        PhpValue::String(string) => leading_number(string).map_or(0.0, |leading| leading.to_float()),
    }
}
