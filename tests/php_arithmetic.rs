//! THE ARITHMETIC OF PHP on its integers and its floats — the tests of `php-arithmetic.spec.ts` of
//! `@blackcube/php-compat`. `php-arithmetic.json` holds what PHP 8.5 gave for every pair of 39 values — 25 integers
//! with the bounds of the 64 bits, 14 floats — and each operation: a row for each left value, a result for each right
//! value.

mod support;

use blackcube_php_compat::{
    PhpError, PhpNumber, php_add, php_divide, php_intdiv, php_modulo, php_multiply, php_subtract,
};
use serde_json::Value;

type Operation = fn(PhpNumber, PhpNumber) -> Result<PhpNumber, PhpError>;

struct Measured {
    values: Vec<PhpNumber>,
    integers: Vec<PhpNumber>,
    measurement: Value,
}

impl Measured {
    fn read() -> Measured {
        let measurement = support::measurement(include_str!("support/php-arithmetic.json"));
        let values = measurement["values"]
            .as_array()
            .expect("the values")
            .iter()
            .map(|written| support::value(written.as_str().expect("a written value")))
            .collect::<Vec<PhpNumber>>();
        let integer_count = measurement["integerCount"].as_u64().expect("the count of integers") as usize;
        let integers = values[..integer_count].to_vec();

        Measured {
            values,
            integers,
            measurement,
        }
    }

    /// The rows of an operation: a row for each left value, a result for each right value.
    fn rows(&self, operation: &str) -> Vec<Vec<String>> {
        self.measurement[operation]
            .as_array()
            .expect("the rows of the operation")
            .iter()
            .map(|row| {
                row.as_array()
                    .expect("a row")
                    .iter()
                    .map(|result| result.as_str().expect("a written result").to_string())
                    .collect::<Vec<String>>()
            })
            .collect::<Vec<Vec<String>>>()
    }
}

/// What an operation gives here, written as the PHP wrote its own: an integer, a float, or the error and its message.
fn result(operation: Operation, left: PhpNumber, right: PhpNumber) -> String {
    match operation(left, right) {
        Ok(computed) => support::written(computed),
        Err(error) => support::written_error(&error),
    }
}

/// The pairs of the corpus an operation does not compute as the PHP did.
fn gaps(operation: Operation, values: &[PhpNumber], rows: &[Vec<String>]) -> Vec<[String; 4]> {
    let mut found = Vec::new();

    for (left_index, row) in rows.iter().enumerate() {
        for (right_index, measured) in row.iter().enumerate() {
            let computed = result(operation, values[left_index], values[right_index]);

            if support::is_same(measured, &computed) == false {
                found.push([
                    support::written(values[left_index]),
                    support::written(values[right_index]),
                    measured.clone(),
                    computed,
                ]);
            }
        }
    }

    found
}

/// An operation of integers, on the integers of the corpus.
fn integers(
    operation: fn(i64, i64) -> Result<i64, PhpError>,
    left: PhpNumber,
    right: PhpNumber,
) -> Result<PhpNumber, PhpError> {
    match (left, right) {
        (PhpNumber::Integer(left_integer), PhpNumber::Integer(right_integer)) => {
            operation(left_integer, right_integer).map(PhpNumber::Integer)
        }
        _ => panic!("the operation takes integers"),
    }
}

fn division_by_zero(message: &str) -> PhpError {
    PhpError::DivisionByZero(message.to_string())
}

#[test]
fn holds_the_measured_corpus() {
    let measured = Measured::read();

    assert_eq!(measured.values.len(), 39);
    assert_eq!(measured.integers.len(), 25);
    assert!(measured.integers.iter().all(|integer| integer.is_integer() == true));
    assert_eq!(measured.rows("add").concat().len(), 1521);
    assert_eq!(measured.rows("intdiv").concat().len(), 625);
}

#[test]
fn adds_every_measured_pair_as_php_does() {
    let measured = Measured::read();

    assert_eq!(
        gaps(
            |left, right| Ok(php_add(left, right)),
            &measured.values,
            &measured.rows("add")
        ),
        Vec::<[String; 4]>::new()
    );
}

#[test]
fn subtracts_every_measured_pair_as_php_does() {
    let measured = Measured::read();

    assert_eq!(
        gaps(
            |left, right| Ok(php_subtract(left, right)),
            &measured.values,
            &measured.rows("subtract")
        ),
        Vec::<[String; 4]>::new()
    );
}

#[test]
fn multiplies_every_measured_pair_as_php_does() {
    let measured = Measured::read();

    assert_eq!(
        gaps(
            |left, right| Ok(php_multiply(left, right)),
            &measured.values,
            &measured.rows("multiply")
        ),
        Vec::<[String; 4]>::new()
    );
}

#[test]
fn divides_every_measured_pair_as_php_does() {
    let measured = Measured::read();

    assert_eq!(
        gaps(php_divide, &measured.values, &measured.rows("divide")),
        Vec::<[String; 4]>::new()
    );
}

#[test]
fn divides_every_measured_pair_of_integers_without_remainder_as_php_does() {
    let measured = Measured::read();

    assert_eq!(
        gaps(
            |left, right| integers(php_intdiv, left, right),
            &measured.integers,
            &measured.rows("intdiv")
        ),
        Vec::<[String; 4]>::new()
    );
}

#[test]
fn gives_the_remainder_of_every_measured_pair_of_integers_as_php_does() {
    let measured = Measured::read();

    assert_eq!(
        gaps(
            |left, right| integers(php_modulo, left, right),
            &measured.integers,
            &measured.rows("modulo")
        ),
        Vec::<[String; 4]>::new()
    );
}

#[test]
fn gives_a_float_past_the_64_bits() {
    assert_eq!(php_add(9223372036854775807, 1), PhpNumber::Float(9223372036854775808.0));
    assert_eq!(
        php_multiply(3037000500, 3037000500),
        PhpNumber::Float(3037000500.0 * 3037000500.0)
    );
    assert_eq!(
        php_multiply(3037000499, 3037000499),
        PhpNumber::Integer(9223372030926249001)
    );
    assert_eq!(php_subtract(i64::MIN, 1), PhpNumber::Float(-9223372036854775808.0));
}

#[test]
fn gives_an_integer_for_an_exact_division_and_a_float_otherwise() {
    assert_eq!(php_divide(6, 3), Ok(PhpNumber::Integer(2)));
    assert_eq!(php_divide(1, 3), Ok(PhpNumber::Float(1.0 / 3.0)));
    assert_eq!(php_divide(6.0, 3), Ok(PhpNumber::Float(2.0)));
    assert_eq!(php_divide(i64::MIN, -1), Ok(PhpNumber::Float(9223372036854775808.0)));
}

#[test]
fn refuses_a_division_by_zero_with_the_errors_of_php() {
    assert_eq!(php_divide(1, 0), Err(division_by_zero("Division by zero")));
    assert_eq!(php_divide(1.5, -0.0), Err(division_by_zero("Division by zero")));
    assert_eq!(php_intdiv(1, 0), Err(division_by_zero("Division by zero")));
    assert_eq!(php_modulo(1, 0), Err(division_by_zero("Modulo by zero")));
    assert_eq!(
        php_intdiv(i64::MIN, -1),
        Err(PhpError::Arithmetic(
            "Division of PHP_INT_MIN by -1 is not an integer".to_string()
        ))
    );
    assert!(division_by_zero("Division by zero").is_arithmetic() == true);
    assert_eq!(division_by_zero("Division by zero").name(), "DivisionByZeroError");
}
