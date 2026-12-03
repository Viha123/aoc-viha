use counter::Counter;
use std::{print, println};

use crate::utils;

fn instruction_p1(program: String) -> usize {
    //program is the input
    // distances r - o = 1
    // obbvb
    let waypoints: &str = "roygbv";
    let len = 6;
    // r - o = 1
    // r - v = 5
    // v - r = 1
    let mut ans = 0;
    let mut current = 'r';
    for letter in program.chars() {
        // find that letter in roygbv
        let next = letter;
        let next_index = waypoints.find(next).unwrap();
        let current_index = waypoints.find(current).unwrap();
        if next_index > current_index {
            ans += next_index - current_index
        } else {
            ans += len + next_index - current_index
        }
        current = next;
        // println!("current: {current}, next: {next} , current_index: {current_index}, next_index: {next_index}, ans: {ans}");
    }

    ans
}
fn instruction_p2(program: String) -> usize {
    // rearrange
    let waypoints = String::from("oygbvr");
    let mut counts: Vec<(char, usize)> = program.chars().collect::<Counter<_>>().most_common();
    counts.sort_by(|a, b| waypoints.find(b.0).cmp(&waypoints.find(a.0)));
    let mut new_program = String::from("");
    for c in counts {
        new_program = new_program + &String::from(c.0).repeat(c.1)
    }
    instruction_p1(new_program)
}
pub fn driver() {
    let ans1 = instruction_p1(utils::return_lines()[0].clone());
    let ans2 = instruction_p2(utils::return_lines()[0].clone());
    println!("P1: {ans1} \nP2: {ans2}");
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, ptr::eq};

    use super::*; // Imports everything from above module
    #[test]
    fn test_cases_p1() {
        assert_eq!(instruction_p1(String::from("obbvb")), 16 as usize);
        assert_eq!(instruction_p1(String::from("roygbv")), 11 as usize);
        assert_eq!(instruction_p1(String::from("vbgyor")), 30 as usize);
        assert_eq!(instruction_p1(String::from("vvvvvv")), 35 as usize);
    }
    #[test]
    fn test_cases_p2() {
        assert_eq!(instruction_p2(String::from("vrvbvg")), 33 as usize);
        assert_eq!(instruction_p2(String::from("groovyyoyo")), 55 as usize);
        assert_eq!(instruction_p2(String::from("roygbvroygbvroygbv")), 103 as usize);
        assert_eq!(instruction_p2(String::from("rybryb")), 32 as usize);
    }
}
