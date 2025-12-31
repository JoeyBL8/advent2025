use crate::assignments::{day_1, day_2};


pub mod util;
pub mod assignments;

const DAY: i32 = 2;

fn main() {
    match DAY {
        1 => day_1::execute(),
        2 => day_2::execute(),
        _ => (),
    }
}
