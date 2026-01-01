use std::{mem, usize};

use crate::util::advent_utils;

const DAY: &str = "day_4";

struct PaperRollGrid<'a> {
    roll_positions: &'a mut Vec<bool>,
    width: usize,
    height: usize,
}

impl PaperRollGrid<'_> {
    fn translate_position_to_index(&self, position_x: i32, position_y: i32) -> Option<usize> {
        if position_x.is_negative()
            || position_y.is_negative()
            || position_x as usize >= self.width
            || position_y as usize >= self.height
        {
            return None;
        }

        Some(position_y as usize * self.width + position_x as usize)
    }

    fn is_position_out_of_bounds(&self, position_x: i32, position_y: i32) -> bool {
        let position = self.translate_position_to_index(position_x, position_y);
        match position {
            None => true,
            Some(value) => value > self.roll_positions.len(),
        }
    }

    fn get_value_at_position(&self, position_x: i32, position_y: i32) -> bool {
        if self.is_position_out_of_bounds(position_x, position_y) {
            false
        } else {
            match self.translate_position_to_index(position_x, position_y) {
                None => false,
                Some(index) => match self.roll_positions.get(index) {
                    Some(value) => *value,
                    None => false,
                },
            }
        }
    }

    fn get_rolls_around_position(&self, position_x: i32, position_y: i32) -> [bool; 8] {
        [
            self.get_value_at_position(position_x, position_y - 1), // middle top
            self.get_value_at_position(position_x + 1, position_y - 1), // right top
            self.get_value_at_position(position_x + 1, position_y), // right middle
            self.get_value_at_position(position_x + 1, position_y + 1), // right bottom
            self.get_value_at_position(position_x, position_y + 1), // middle bottom
            self.get_value_at_position(position_x - 1, position_y + 1), // left bottom
            self.get_value_at_position(position_x - 1, position_y), // left middle
            self.get_value_at_position(position_x - 1, position_y - 1), // left top
        ]
    }

    fn get_roll_positions_to_be_removed(&self) -> Vec<(usize, usize)> {
        let mut vec = Vec::new();

        for pos_x in 0..self.width {
            for pos_y in 0..self.height {
                if !self.get_value_at_position(pos_x as i32, pos_y as i32) {
                    continue;
                }

                let area = self.get_rolls_around_position(pos_x as i32, pos_y as i32);

                let total_rolls = area
                    .iter()
                    .fold(0, |result, value| if *value { result + 1 } else { result });

                if total_rolls < 4 {
                    vec.push((pos_x, pos_y));
                }
            }
        }

        vec.clone()
    }

    fn remove_position(&mut self, position_x: i32, position_y: i32) {
        match self.translate_position_to_index(position_x, position_y) {
            None => (),
            Some(index) => match self.get_value_at_position(position_x, position_y) {
                true => {
                    let _ = mem::replace(&mut self.roll_positions[index], false);
                }
                false => todo!(),
            },
        }
    }
}

pub fn execute() {
    let file = advent_utils::load_files(DAY, false);

    let lines = advent_utils::read_lines(&file);
    let mut items: Vec<bool> = Vec::new();

    let mut width: usize = 1;

    for line in lines {
        width = line.len();
        for char in line.chars() {
            items.push(char == '@')
        }
    }

    let mut items = items.clone();
    let total_items = items.len();
    let height = total_items / width;

    let mut grid = PaperRollGrid {
        roll_positions: &mut items,
        height,
        width,
    };

    let mut count = 0;

    loop {
        let roll_positions_to_remove = grid.get_roll_positions_to_be_removed();
        let total_removed_roll_positions = roll_positions_to_remove.len();
        if total_removed_roll_positions == 0 {
            break;
        }

        for (pos_x, pos_y) in roll_positions_to_remove {
            grid.remove_position(pos_x as i32, pos_y as i32);
        }

        count = count + total_removed_roll_positions;
    }

    println!("Count: {count}");
}
