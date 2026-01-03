use std::ops::Range;

use crate::util::advent_utils;

const DAY: &str = "day_5";

const LENGTH_CHECK_MSG: &str = "Length was checked beforehand";
const VALUE_CHECK_MSG: &str = "The input is validated to be an integer";

pub fn execute() {
    let file = advent_utils::load_files(DAY, false);

    let lines = advent_utils::read_lines(&file);

    let mut ranges: Vec<Range<u128>> = Vec::new();
    let mut indices: Vec<u128> = Vec::new();

    for line in lines {
        if line.len() == 0 {
            continue;
        }
        let elements: Vec<&str> = line.split("-").collect();
        if elements.len() == 1 {
            match elements.first() {
                None => panic!("Length was checked beforehand"),
                Some(value) => indices.push(value.parse().expect("This value exists")),
            }
        } else if elements.len() == 2 {
            let start: u128 = elements
                .first()
                .expect(LENGTH_CHECK_MSG)
                .parse()
                .expect(VALUE_CHECK_MSG);

            let end: u128 = elements
                .last()
                .expect(LENGTH_CHECK_MSG)
                .parse()
                .expect(VALUE_CHECK_MSG);

            ranges.push(start..(end + 1));
        }
    }

    let mut fresh_ingredients = 0;

    'ingredient_loop: for ingredient in indices {
        for range in ranges.clone() {
            if range.contains(&ingredient) {
                fresh_ingredients += 1;
                continue 'ingredient_loop;
            }
        }
    }

    println!("{fresh_ingredients}");
    let mut sorted_ranges = ranges.clone();
    sorted_ranges.sort_by(|a, b| a.start.cmp(&b.start));

    let mut latest_range = sorted_ranges.first().expect(LENGTH_CHECK_MSG).clone();
    let mut final_ranges: Vec<Range<u128>> = Vec::new();

    for range in &sorted_ranges {
        if range.start == latest_range.start && range.end == latest_range.end {
            continue;
        }

        if range.start <= latest_range.end {
            latest_range = latest_range.start..latest_range.end.max(range.end);
        } else {
            final_ranges.push(latest_range.clone());
            latest_range = range.clone();
        }
    }

    final_ranges.push(latest_range);

    let total = final_ranges
        .iter()
        .fold(0, |sum, range| sum + range.clone().count());

    println!("{:?}", total);
}
