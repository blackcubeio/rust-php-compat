//! THE CAST TO A FLOAT — the tests of `php-floatval.spec.ts` of `@blackcube/php-compat` for what is ported.
//! `php-floatval.json` holds what PHP 8.5 gave: `[value, (float) $value written with all its digits]` for 138 values,
//! 133 scalars and 5 lists and objects, which a typed call does not take.

mod support;

use blackcube_php_compat::{PhpValue, php_floatval};

/// The float PHP wrote: all its digits, or the name of what JSON does not hold.
fn written(float: &str) -> f64 {
    match float {
        "INF" => f64::INFINITY,
        "-INF" => f64::NEG_INFINITY,
        "NAN" => f64::NAN,
        digits => digits.parse::<f64>().expect("a written float"),
    }
}

/// Whether two floats are the same one: both NaN, or the same bits — `0.0` is not `-0.0`.
fn is_same(measured: f64, computed: f64) -> bool {
    (measured.is_nan() == true && computed.is_nan() == true) || measured.to_bits() == computed.to_bits()
}

#[test]
fn casts_every_measured_scalar_to_a_float_as_php_does() {
    let measurement = support::measurement(include_str!("support/php-floatval.json"));
    let pairs = support::pairs(&measurement, "floats");
    let mut played = 0;
    let mut gaps = Vec::new();

    for (value, float) in &pairs {
        if let Some(scalar) = support::scalar(value) {
            let computed = php_floatval(scalar);

            played += 1;
            if is_same(written(float.as_str().expect("a written float")), computed) == false {
                gaps.push(format!("{value}: {float} measured, {computed} computed"));
            }
        }
    }

    assert_eq!(pairs.len(), 138);
    assert_eq!(played, 133);
    assert_eq!(gaps, Vec::<String>::new());
}

#[test]
fn reads_the_number_a_string_starts_with() {
    assert_eq!(php_floatval("12abc"), 12.0);
    assert_eq!(php_floatval(" 1.5"), 1.5);
    assert_eq!(php_floatval("1e3abc"), 1000.0);
    assert_eq!(php_floatval("abc"), 0.0);
    assert_eq!(php_floatval("1e999"), f64::INFINITY);
}

#[test]
fn casts_a_boolean_an_integer_and_null_as_php_does() {
    assert_eq!(php_floatval(true), 1.0);
    assert_eq!(php_floatval(false), 0.0);
    assert_eq!(php_floatval(PhpValue::Null), 0.0);
    assert_eq!(php_floatval(i64::MAX), 9223372036854775808.0);
}
