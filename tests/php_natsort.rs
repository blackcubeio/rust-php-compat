//! THE NATURAL ORDER — `php-natsort.json` holds what PHP 8.5 gave: 77 values, for every ordered pair of them whether
//! `natsort()` puts the second before the first (5929 pairs, a row of `0` and `1` per value), and 11 lists with what
//! `natsort()` makes of them. `@blackcube/php-compat` has no `natsort`: the measurement was taken for this crate.

mod support;

use blackcube_php_compat::php_natsort;
use serde_json::Value;

/// The strings of a measured list.
fn strings(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a measured list")
        .iter()
        .map(|value| value.as_str().expect("a measured string").to_string())
        .collect::<Vec<String>>()
}

#[test]
fn sorts_every_measured_list_as_php_does() {
    let measurement = support::measurement(include_str!("support/php-natsort.json"));
    let lists = support::pairs(&measurement, "lists");
    let mut sizes = Vec::new();
    let mut gaps = Vec::new();

    for (list, sorted) in &lists {
        let mut computed = strings(list);

        php_natsort(&mut computed);
        sizes.push(computed.len());
        if computed != strings(sorted) {
            gaps.push(format!("{list}: {sorted} measured, {computed:?} computed"));
        }
    }

    assert_eq!(sizes, vec![0, 1, 13, 5, 31, 30, 9, 8, 300, 77, 77]);
    assert_eq!(gaps, Vec::<String>::new());
}

#[test]
fn orders_every_measured_pair_as_php_does() {
    let measurement = support::measurement(include_str!("support/php-natsort.json"));
    let values = strings(&measurement["values"]);
    let rows = strings(&measurement["pairs"]);
    let mut played = 0;
    let mut gaps = Vec::new();

    for (left, row) in values.iter().zip(&rows) {
        for (right, measured) in values.iter().zip(row.chars()) {
            let mut pair = [left.as_str(), right.as_str()];

            php_natsort(&mut pair);
            played += 1;

            let is_swapped = pair != [left.as_str(), right.as_str()];
            if is_swapped != (measured == '1') {
                gaps.push(format!(
                    "{left:?} then {right:?}: {measured} measured, {pair:?} computed"
                ));
            }
        }
    }

    assert_eq!(values.len(), 77);
    assert_eq!(rows.len(), 77);
    assert_eq!(played, 5929);
    assert_eq!(gaps, Vec::<String>::new());
}

#[test]
fn puts_a_number_after_the_smaller_one_whatever_its_length() {
    let mut chunks = vec!["f.part10", "f.part2", "f.part1"];

    php_natsort(&mut chunks);

    assert_eq!(chunks, ["f.part1", "f.part2", "f.part10"]);
}

#[test]
fn reads_a_number_that_starts_with_a_zero_as_a_fraction() {
    let mut names = vec!["a1", "a010", "a01", "a001"];

    php_natsort(&mut names);

    assert_eq!(names, ["a001", "a01", "a010", "a1"]);
}

#[test]
fn keeps_the_values_the_order_does_not_tell_apart_in_the_order_they_came_in() {
    let mut spaced_last = vec!["f.part2", "f.part 2"];
    let mut spaced_first = vec!["f.part 2", "f.part2"];

    php_natsort(&mut spaced_last);
    php_natsort(&mut spaced_first);

    assert_eq!(spaced_last, ["f.part2", "f.part 2"]);
    assert_eq!(spaced_first, ["f.part 2", "f.part2"]);
}

#[test]
fn sorts_strings_and_bytes_alike() {
    let mut strings = vec!["10".to_string(), "9".to_string(), "1".to_string()];
    let mut bytes = vec![b"10".to_vec(), b"9".to_vec(), b"1".to_vec()];
    let mut slices: [&[u8]; 3] = [b"10", b"9", b"1"];

    php_natsort(&mut strings);
    php_natsort(&mut bytes);
    php_natsort(&mut slices);

    assert_eq!(strings, ["1", "9", "10"]);
    assert_eq!(bytes, [b"1".to_vec(), b"9".to_vec(), b"10".to_vec()]);
    assert_eq!(slices, [b"1".as_slice(), b"9".as_slice(), b"10".as_slice()]);
}
