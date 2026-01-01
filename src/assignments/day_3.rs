use std::cmp::Ordering;
use std::mem;

use crate::util::advent_utils;

const DAY: &str = "day_3";

const BATTERY_AMOUNT: i32 = 12;

pub fn execute() {
    let files = advent_utils::load_files(DAY, false);
    let lines = advent_utils::read_lines(&files);

    let result = lines.fold(0, |sum, line| sum + retrieve_largest(line, BATTERY_AMOUNT));

    println!("{}", result);
}

fn retrieve_largest(value: &str, battery_amount: i32) -> u128 {
    let elements: Vec<i32> = value
        .split("")
        .filter(|value| value.len() > 0)
        .map(|char| char.parse().expect(""))
        .collect();

    let mut previous_index: usize = 0;
    let mut value_vector: Vec<i32> = Vec::with_capacity(battery_amount as usize);

    'indexed_loop: for i in 0..battery_amount {
        value_vector.push(0);
        let num_index = i as usize;
        let offset: usize = battery_amount as usize - (num_index + 1);
        for (index, item) in elements.iter().enumerate() {
            if index == elements.len() - offset {
                continue 'indexed_loop;
            }
            if index <= previous_index && num_index != 0 {
                continue;
            }
            let previous_value = value_vector.get(num_index).expect("This always exists");

            let value_to_compare = item;
            if value_to_compare.cmp(&previous_value) == Ordering::Greater {
                previous_index = index.clone();
                let _ = mem::replace(&mut value_vector[num_index], value_to_compare.clone());
            };
        }
    }

    let mut builder = String::from("");

    for element in value_vector {
        builder.push_str(&element.to_string());
    }

    // println!("{} Found number {}", value, builder);

    builder.parse().expect("This is always a number")
}
