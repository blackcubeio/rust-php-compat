//! THE FLOATS AS PHP WRITES THEM — the tests of `php-float.spec.ts` of `@blackcube/php-compat`. `php-floats.json`
//! holds `[value, (string) (float) value]` pairs measured with PHP 8.5, `precision = 14`.

mod support;

use blackcube_php_compat::php_float;

#[test]
fn writes_the_floats_of_the_specification() {
    assert_eq!(php_float(1.0 / 3.0), "0.33333333333333");
    assert_eq!(php_float(2.0 / 3.0), "0.66666666666667");
    assert_eq!(php_float(0.5), "0.5");
    assert_eq!(php_float(1.5e-5), "1.5E-5");
    assert_eq!(php_float(1e25), "1.0E+25");
    assert_eq!(php_float(45.5), "45.5");
}

#[test]
fn writes_the_whole_numbers_without_a_fraction() {
    assert_eq!(php_float(90.0), "90");
    assert_eq!(php_float(-90.0), "-90");
    assert_eq!(php_float(0.0), "0");
    assert_eq!(php_float(-0.0), "-0");
}

#[test]
fn writes_what_is_not_a_number_as_php_does() {
    assert_eq!(php_float(f64::NAN), "NAN");
    assert_eq!(php_float(f64::INFINITY), "INF");
    assert_eq!(php_float(f64::NEG_INFINITY), "-INF");
}

#[test]
fn writes_every_measured_float_as_php_does() {
    let measurement = support::measurement(include_str!("support/php-floats.json"));
    let pairs = measurement.as_array().expect("the pairs of the measurement");
    let gaps = pairs
        .iter()
        .filter_map(|pair| {
            let value = pair[0].as_f64().expect("a measured float");
            let written = pair[1].as_str().expect("a written float");
            let computed = php_float(value);

            match computed == written {
                true => None,
                false => Some(format!("{value:e}: {written} measured, {computed} computed")),
            }
        })
        .collect::<Vec<String>>();

    assert!(pairs.len() > 4000);
    assert_eq!(gaps, Vec::<String>::new());
}

#[test]
fn rounds_a_value_half_way_at_the_15th_digit_as_php_does() {
    let half_way = [
        (123456789012345.0, "1.2345678901234E+14"),
        (123456789012335.0, "1.2345678901234E+14"),
        (123456789012355.0, "1.2345678901236E+14"),
        (12345678901234.5, "12345678901234"),
        (12345678901233.5, "12345678901234"),
        (1234567890123.25, "1234567890123.2"),
        (1234567890123.75, "1234567890123.8"),
        (10000000000000.5, "10000000000000"),
        (10000000000001.5, "10000000000002"),
        (99999999999999.5, "1.0E+14"),
        (99999999999998.5, "99999999999998"),
        (562949953421312.5, "5.6294995342131E+14"),
        (562949953421311.5, "5.6294995342131E+14"),
        (1000000000000.125, "1000000000000.1"),
        (1000000000000.375, "1000000000000.4"),
        (8.5e-320, "8.4999053710528E-320"),
        (123456789012345678.0, "1.2345678901235E+17"),
    ];

    for (value, written) in half_way {
        assert_eq!(php_float(value), written, "{value:e}");
    }
}
