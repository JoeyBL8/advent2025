

pub mod advent_utils {
    use std::fs;

    pub fn load_files(day_ref: &str, example: bool) -> String {
        let mut path = String::from("items/");
        path.push_str(day_ref);
        if example {
            path.push_str("_example");
        }
        path.push_str(".txt");
        fs::read_to_string(&path).expect("This file should exist")
    }

    fn strip_carriage_return(line: &str) -> &str {
            if line.ends_with("\r") {
                let mut chars = line.chars();
                chars.next_back();
                chars.as_str()
            } else {
                line
            }
    } 

    pub fn read_lines<'a>(value: &'a str) -> impl Iterator<Item = &'a str> {
        return value.split("\n")
        .map(strip_carriage_return);
    }
}