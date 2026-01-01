use crate::assignments::{day_1, day_2, day_3, day_4};


pub mod util;
pub mod assignments;

const DAY: i32 = 4;

fn main() {
    match DAY {
        1 => day_1::execute(),
        2 => day_2::execute(),
        3 => day_3::execute(),
        4 => day_4::execute(),
        _ => (),
    }
}
