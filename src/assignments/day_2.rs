use crate::util::advent_utils;

const DAY: &str = "day_2";

struct FileRange {
    starts_at: i64,
    ends_at: i64,
}

impl FileRange {
    fn invalid_id_sum(&self) -> i128 {
        let mut cumulative: i128 = 0;
        'outer: for i in self.starts_at..(self.ends_at + 1) {
            let number_str = i.to_string();
            let len = number_str.len();

            for section_length in 1 .. (len / 2) + 1 {
                if len % section_length != 0 { continue }
                let sections = len / section_length;
                let base= &number_str[..section_length];
                if base.repeat(sections) == number_str {
                    cumulative += i as i128;
                    continue 'outer;
                }
            }
        }
    
        cumulative
    }

}

pub fn execute() {
    let file = advent_utils::load_files(DAY, false);

    let ranges = file.split(",").map(|value| {
        let values: Vec<_> = value.split("-").map(|number| number.parse::<i64>().expect("Should be a number")).collect();
        FileRange {
            starts_at: values.first().expect("This value exists").clone(),
            ends_at: values.last().expect("This value exists").clone(),
        }
    });

    let result = ranges.fold(0, |sum, range| sum + range.invalid_id_sum());

    println!("Result: {result}");
}