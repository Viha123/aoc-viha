use std::{collections::HashMap, println};

use super::utils;
use counter::Counter;
fn part1() -> i32 {
    let input = utils::return_lines();
    let ids = input
        .into_iter()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Counter<_>>()
        .k_most_common_ordered(3)
        .iter().fold(1, |acc, x| acc * x.0);
    ids
}

fn part2() -> i32 {
    let input = utils::return_lines();
    let ids = input
        .into_iter()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Counter<_>>()
        .most_common()
        .into_iter().rev().collect::<Vec<(i32, usize)>>();
    return ids[0].0 * ids[1].0 * ids[2].0;
      
}
pub fn driver() {
    let ans1 = part1();
    let ans2 = part2();
    println!("{}", ans1);
    println!("{}", ans2);
}

#[cfg(test)]
mod tests {
    use super::*; // Imports everything from above module
}
