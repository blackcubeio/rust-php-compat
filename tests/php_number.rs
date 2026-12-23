//! THE NUMBERS OF PHP AND THE CAST TO AN INTEGER — the tests of `php-number.spec.ts` of `@blackcube/php-compat` for
//! what is ported. `php-number.json` holds what PHP 8.5 gave: `[value, (string) (int) $value]` for 138 values, 133
//! scalars and 5 lists and objects, which a typed call does not take.

mod support;

use blackcube_php_compat::{PhpNumber, PhpValue, php_integer};

#[test]
fn casts_every_measured_scalar_to_an_integer_as_php_does() {
    let measurement = support::measurement(include_str!("support/php-number.json"));
    let pairs = support::pairs(&measurement, "integers");
    let mut played = 0;
    let mut gaps = Vec::new();

    for (value, written) in &pairs {
        if let Some(scalar) = support::scalar(value) {
            let computed = php_integer(scalar).to_string();

            played += 1;
            if written.as_str() != Some(computed.as_str()) {
                gaps.push(format!("{value}: {written} measured, {computed} computed"));
            }
        }
    }

    assert_eq!(pairs.len(), 138);
    assert_eq!(played, 133);
    assert_eq!(gaps, Vec::<String>::new());
}

#[test]
fn reads_the_number_a_string_starts_with() {
    assert_eq!(php_integer("12abc"), 12);
    assert_eq!(php_integer(" 12"), 12);
    assert_eq!(php_integer("1e3abc"), 1000);
    assert_eq!(php_integer("abc"), 0);
}

#[test]
fn keeps_the_integer_of_a_string_within_the_64_bits_and_wraps_a_float_around_them() {
    assert_eq!(php_integer("9223372036854775808"), 9223372036854775807);
    assert_eq!(php_integer("-1e30"), i64::MIN);
    assert_eq!(php_integer(9.3e18), -9146744073709551616);
    assert_eq!(php_integer(1e25), 1590897979265384448);
}

#[test]
fn casts_nan_and_the_infinite_to_zero() {
    assert_eq!(php_integer(f64::NAN), 0);
    assert_eq!(php_integer(f64::INFINITY), 0);
    assert_eq!(php_integer(f64::NEG_INFINITY), 0);
}

#[test]
fn casts_a_boolean_a_number_and_null_as_php_does() {
    assert_eq!(php_integer(true), 1);
    assert_eq!(php_integer(false), 0);
    assert_eq!(php_integer(PhpValue::Null), 0);
    assert_eq!(php_integer(PhpNumber::Integer(-12)), -12);
    assert_eq!(php_integer(PhpNumber::Float(-1.9)), -1);
}

#[test]
fn tells_an_integer_from_a_float() {
    assert_eq!(PhpNumber::Integer(1), PhpNumber::Integer(1));
    assert_ne!(PhpNumber::Integer(1), PhpNumber::Float(1.0));
    assert!(PhpNumber::Integer(1).is_integer() == true);
    assert!(PhpNumber::Float(1.0).is_integer() == false);
    assert_eq!(PhpNumber::Integer(i64::MAX).to_float(), 9223372036854775808.0);
}

#[test]
fn compares_a_number_to_an_integer_as_php_does() {
    assert!((PhpNumber::Integer(1) > 0) == true);
    assert!((PhpNumber::Integer(-1) > 0) == false);
    assert!((PhpNumber::Integer(0) > 0) == false);
    assert!((PhpNumber::Float(0.5) > 0) == true);
    assert!((PhpNumber::Float(-0.0) > 0) == false);
    assert!((PhpNumber::Float(f64::NAN) > 0) == false);
    assert!((PhpNumber::Float(1.0) == 1) == true);
    assert!((PhpNumber::Integer(2) <= 2) == true);
}
