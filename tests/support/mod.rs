//! What the tests share: the notation of the measurements taken on PHP 8.5 — `i:<digits>` is an integer,
//! `f:<8 bytes in hexadecimal>` a float, `e:<error>:<message>` an error. The measurements are the ones of
//! `@blackcube/php-compat` (`tests/support/fixtures`): never edited to make a test pass.

#![allow(dead_code)]

use blackcube_php_compat::{PhpError, PhpNumber, PhpValue};
use serde_json::Value;

/// A measurement, read.
pub fn measurement(content: &str) -> Value {
    serde_json::from_str(content).expect("the measurement parses")
}

/// The scalar of PHP a measured value is: `null`, a boolean, an integer, a float (PHP writes it with a fraction or an
/// exponent) or a string. `None` for a list and for an object, which a typed call does not take.
pub fn scalar(value: &Value) -> Option<PhpValue<'_>> {
    match value {
        Value::Null => Some(PhpValue::Null),
        Value::Bool(boolean) => Some(PhpValue::Boolean(*boolean)),
        Value::Number(number) => Some(match number.as_i64() {
            Some(integer) => PhpValue::Integer(integer),
            None => PhpValue::Float(number.as_f64().expect("a float")),
        }),
        Value::String(string) => Some(PhpValue::String(string)),
        Value::Array(_) => None,
        Value::Object(_) => None,
    }
}

/// The pairs of a measurement: `[value, what PHP gave for it]`.
pub fn pairs<'a>(measurement: &'a Value, name: &str) -> Vec<(&'a Value, &'a Value)> {
    measurement[name]
        .as_array()
        .expect("the pairs of the measurement")
        .iter()
        .map(|pair| (&pair[0], &pair[1]))
        .collect::<Vec<(&Value, &Value)>>()
}

/// The value PHP wrote: `i:<digits>` is an integer, `f:<8 bytes in hexadecimal>` a float.
pub fn value(written: &str) -> PhpNumber {
    let content = &written[2..];

    match written.starts_with("i:") {
        true => PhpNumber::Integer(content.parse::<i64>().expect("an integer of 64 bits")),
        false => PhpNumber::Float(f64::from_bits(
            u64::from_str_radix(content, 16).expect("the 8 bytes of a float"),
        )),
    }
}

/// A number written as the PHP wrote its own.
pub fn written(number: PhpNumber) -> String {
    match number {
        PhpNumber::Integer(integer) => format!("i:{integer}"),
        PhpNumber::Float(float) => format!("f:{:016x}", float.to_bits()),
    }
}

/// An error written as the PHP wrote its own: its name and its message.
pub fn written_error(error: &PhpError) -> String {
    format!("e:{}:{}", error.name(), error.message())
}

/// Whether two written results are the same: the same text, or two floats that are both NaN.
pub fn is_same(measured: &str, computed: &str) -> bool {
    let are_both_nan = measured.starts_with("f:") == true
        && computed.starts_with("f:") == true
        && value(measured).to_float().is_nan() == true
        && value(computed).to_float().is_nan() == true;

    measured == computed || are_both_nan == true
}
