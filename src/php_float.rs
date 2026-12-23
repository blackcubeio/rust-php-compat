//! A float as PHP writes it — `php-float.ts` of `@blackcube/php-compat`.

/// The significant digits PHP writes a float with (`precision = 14`).
const PRECISION: usize = 14;

/// The digits of a positive float rounded to the precision, trailing zeros dropped, and the position of the decimal
/// point counted from their start (`0.<digits> × 10^point_position`). The standard library rounds the exact value of
/// the float, to the nearest and to the even digit when exactly half way — the rounding of PHP.
fn rounded_decimal(value: f64) -> (String, i32) {
    let written = format!("{:.*e}", PRECISION - 1, value);
    let (mantissa, exponent) = written.split_once('e').unwrap_or((written.as_str(), "0"));
    let digits = mantissa.replace('.', "");
    let digits = digits.trim_end_matches('0');

    (
        match digits.is_empty() {
            true => "0".to_string(),
            false => digits.to_string(),
        },
        exponent.parse::<i32>().unwrap_or(0) + 1,
    )
}

/// A float written as PHP writes it when it casts it to a string: 14 significant digits, trailing zeros dropped,
/// the exponent form outside of `1.0E-4 … 1.0E+14` (`45.5`, `0.33333333333333`, `1.0E+25`).
///
/// A float written in a SQL, in the name of a derived file, the bounds of a tree: they are the same in PHP and here
/// only when the float is written the same way.
pub fn php_float(value: f64) -> String {
    if value.is_nan() == true {
        "NAN".to_string()
    } else if value.is_infinite() == true {
        match value > 0.0 {
            true => "INF".to_string(),
            false => "-INF".to_string(),
        }
    } else if value == 0.0 {
        match value.is_sign_negative() {
            true => "-0".to_string(),
            false => "0".to_string(),
        }
    } else {
        let (digits, point_position) = rounded_decimal(value.abs());
        let exponent = point_position - 1;
        let written = if point_position < -3 || point_position > PRECISION as i32 {
            let fraction = match digits.len() > 1 {
                true => &digits[1..],
                false => "0",
            };
            let sign = match exponent < 0 {
                true => '-',
                false => '+',
            };

            format!("{}.{fraction}E{sign}{}", &digits[..1], exponent.abs())
        } else if point_position <= 0 {
            format!("0.{}{digits}", "0".repeat(-point_position as usize))
        } else if digits.len() <= point_position as usize {
            format!("{digits}{}", "0".repeat(point_position as usize - digits.len()))
        } else {
            format!(
                "{}.{}",
                &digits[..point_position as usize],
                &digits[point_position as usize..]
            )
        };

        match value < 0.0 {
            true => format!("-{written}"),
            false => written,
        }
    }
}
