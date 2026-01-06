use crate::util::advent_utils;

const DAY: &str = "day_6";

enum Operator {
    multiply,
    add,
    undefined,
}   

struct MathProblemSet<'a> {
    items: &'a Vec<u32>,
    operator: Operator,
}

impl MathProblemSet<_> {
    fn calculate_sum(&self) -> u128 {
        self.items.iter().fold(0, |sum, item| {
            if sum == 0 {
                item.clone() as u128
            } else {
                self.apply_operator(sum, item.clone())
            }
        })
    }

    fn apply_operator(&self, left: u128, right: u32) -> u128 {
        match self.operator {
            Operator::multiply => left * right as u128,
            Operator::add => left + right as u128,
            Operator::undefined => left,
        }
    }
}

pub fn execute() {
    let file = advent_utils::load_files(DAY, true);

    let cells: Vec<Vec<&str>> = advent_utils::read_lines(&file)
        .map(|entry| entry.split(" ").filter(|item| !item.is_empty()).collect())
        .collect();
    
    let length = cells.len();

    let mut problems: Vec<&'a mut MathProblemSet> = Vec::new();

    for (cell_index, columns) in cells.iter().enumerate() {
        if cell_index == 0 {
            problems.push(&mut MathProblemSet { items: & mut Vec::new(), operator: Operator::undefined });
        }
        let is_operator_definition = cell_index == length - 1;
        for (column_index, item) in columns.iter().enumerate() {
            
        }
    }
    
    println!("{cells:?}");
}
