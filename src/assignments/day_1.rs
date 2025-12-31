use crate::util::advent_utils;

const DAY: &str = "day_1";
const WHEEL_SIZE: i32 = 100;

struct Accumulator {
    current_value: i32,
    zeroes_found: i32,
}

impl Accumulator {
    fn accumulate_v2(&self, value: i32) -> Accumulator {
        let hundred_zeroes = value.abs() / WHEEL_SIZE;

        let remainder = value.abs() % WHEEL_SIZE;

        let new_value = if value.is_negative() {
            self.current_value - remainder
        } else {
            self.current_value + remainder
        };

        let (normalized, extra_zero) = match new_value {
            v if v.is_negative() && self.current_value == 0 => (WHEEL_SIZE - v.abs(), 0),
            v if v.is_negative() => (WHEEL_SIZE - v.abs(), 1),
            v if v >= 100 => (v - WHEEL_SIZE, 1),
            v if v == 0 => (v, 1),
            v => (v, 0),
        };

        let direction = if value.is_negative() { "Left" } else { "right" };

        let zeroes_found = hundred_zeroes + extra_zero;

        let previous_value = self.current_value;

        println!(
            "Moved {value} to the {direction} from {previous_value} to {normalized}, reaching 0 {zeroes_found} times"
        );

        return Accumulator {
            current_value: normalized,
            zeroes_found: self.zeroes_found + zeroes_found,
        };
    }

    fn accumulate(&self, value: i32) -> Accumulator {
        let new_value = (self.current_value + value) % 100;
        Accumulator {
            current_value: new_value,
            zeroes_found: match new_value {
                0 => self.zeroes_found + 1,
                _ => self.zeroes_found,
            },
        }
    }
}

pub fn execute() {
    let files = advent_utils::load_files(DAY, false);

    let result = advent_utils::read_lines(&files).map(|line| {
        let left: &str = &line[0..1];
        let right: &str = &line[1..];

        let parsed: i32 = right.parse().expect("This should always be a number");

        match left {
            "R" => parsed,
            "L" => -parsed,
            _ => panic!("This should never happen"),
        }
    });

    let (positionv1, positionv2) = result.fold(
        (
            Accumulator {
                current_value: 50,
                zeroes_found: 0,
            },
            Accumulator {
                current_value: 50,
                zeroes_found: 0,
            },
        ),
        |sum, i| (sum.0.accumulate(i), sum.1.accumulate_v2(i)),
    );

    let valuev1 = positionv1.zeroes_found;
    let valuev2 = positionv2.zeroes_found;
    println!("positionv1: {valuev1}, positionv2: {valuev2}");
}
