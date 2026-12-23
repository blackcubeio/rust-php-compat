//! The arithmetic of PHP — `php-arithmetic.ts` of `@blackcube/php-compat`: two integers give an integer while the
//! result holds in 64 bits and a float past them, a float on either side gives a float.

use crate::error::PhpError;
use crate::php_number::PhpNumber;

/// `$left + $right`. Two integers give an integer, and a float when the sum is past the 64 bits; a float on either
/// side gives a float.
pub fn php_add(left: impl Into<PhpNumber>, right: impl Into<PhpNumber>) -> PhpNumber {
    let left = left.into();
    let right = right.into();
    let sum = match (left, right) {
        (PhpNumber::Integer(left_integer), PhpNumber::Integer(right_integer)) => {
            left_integer.checked_add(right_integer)
        }
        _ => None,
    };

    match sum {
        Some(integer) => PhpNumber::Integer(integer),
        None => PhpNumber::Float(left.to_float() + right.to_float()),
    }
}

/// `$left / $right`. Two integers give an integer when the division is exact, a float otherwise; a float on either
/// side gives a float.
///
/// A `DivisionByZeroError` when the divisor is zero, integer or float.
pub fn php_divide(left: impl Into<PhpNumber>, right: impl Into<PhpNumber>) -> Result<PhpNumber, PhpError> {
    let left = left.into();
    let right = right.into();

    match right.to_float() == 0.0 {
        true => Err(PhpError::DivisionByZero("Division by zero".to_string())),
        false => {
            let quotient = match (left, right) {
                (PhpNumber::Integer(left_integer), PhpNumber::Integer(right_integer))
                    if left_integer.checked_rem(right_integer) == Some(0) =>
                {
                    left_integer.checked_div(right_integer)
                }
                _ => None,
            };

            Ok(match quotient {
                Some(integer) => PhpNumber::Integer(integer),
                None => PhpNumber::Float(left.to_float() / right.to_float()),
            })
        }
    }
}

/// `intdiv($left, $right)`: the division of two integers, without its remainder.
///
/// A `DivisionByZeroError` when the divisor is zero, an `ArithmeticError` when the smallest integer is divided by
/// `-1`.
pub fn php_intdiv(left: i64, right: i64) -> Result<i64, PhpError> {
    if right == 0 {
        Err(PhpError::DivisionByZero("Division by zero".to_string()))
    } else if left == i64::MIN && right == -1 {
        Err(PhpError::Arithmetic(
            "Division of PHP_INT_MIN by -1 is not an integer".to_string(),
        ))
    } else {
        Ok(left / right)
    }
}

/// `$left % $right`: the remainder of the division of two integers, with the sign of the dividend.
///
/// A `DivisionByZeroError` when the divisor is zero.
pub fn php_modulo(left: i64, right: i64) -> Result<i64, PhpError> {
    match right == 0 {
        true => Err(PhpError::DivisionByZero("Modulo by zero".to_string())),
        false => Ok(left.wrapping_rem(right)),
    }
}

/// `$left * $right`. Two integers give an integer, and a float when the product is past the 64 bits; a float on
/// either side gives a float.
pub fn php_multiply(left: impl Into<PhpNumber>, right: impl Into<PhpNumber>) -> PhpNumber {
    let left = left.into();
    let right = right.into();
    let product = match (left, right) {
        (PhpNumber::Integer(left_integer), PhpNumber::Integer(right_integer)) => {
            left_integer.checked_mul(right_integer)
        }
        _ => None,
    };

    match product {
        Some(integer) => PhpNumber::Integer(integer),
        None => PhpNumber::Float(left.to_float() * right.to_float()),
    }
}

/// `$left - $right`. Two integers give an integer, and a float when the difference is past the 64 bits; a float on
/// either side gives a float.
pub fn php_subtract(left: impl Into<PhpNumber>, right: impl Into<PhpNumber>) -> PhpNumber {
    let left = left.into();
    let right = right.into();
    let difference = match (left, right) {
        (PhpNumber::Integer(left_integer), PhpNumber::Integer(right_integer)) => {
            left_integer.checked_sub(right_integer)
        }
        _ => None,
    };

    match difference {
        Some(integer) => PhpNumber::Integer(integer),
        None => PhpNumber::Float(left.to_float() - right.to_float()),
    }
}
