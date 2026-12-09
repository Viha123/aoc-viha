use crate::utils;
use regex::Regex;
use std::collections::HashSet;
use std::hash::Hash;
use std::mem::take;
use std::thread::current;
use std::{print, println};
#[derive(Debug)]

enum Type {
    Append,
    Mult,
    Div,
    Replace,
    Oct,
    Bksp,
}
struct Element {
    num_a: Option<u8>,
    num_b: Option<u8>,
    op: Type,
}
// at most
impl Element {
    pub fn new(input: String) -> Self {
        if input.contains("->") {
            // let mut two = input.split_off("->").parse().unwrap();
            let couple: Vec<&str> = input.split("->").collect();
            Self {
                num_a: Some(couple[0].parse::<u8>().unwrap()),
                num_b: Some(couple[1].parse::<u8>().unwrap()),
                op: Type::Replace,
            }
        } else if input.contains("oct") {
            Self {
                num_a: None,
                num_b: None,
                op: Type::Oct,
            }
        } else if input.contains("bksp") {
            Self {
                num_a: None,
                num_b: None,
                op: Type::Bksp,
            }
        } else if input.as_bytes()[0] == '*' as u8 {
            Self {
                num_a: Some(input[1..].parse::<u8>().unwrap()),
                num_b: None,
                op: Type::Mult,
            }
        } else if input.as_bytes()[0] == '/' as u8 {
            Self {
                num_a: Some(input[1..].parse::<u8>().unwrap()),
                num_b: None,
                op: Type::Div,
            }
        } else {
            Self {
                num_a: Some(input.parse::<u8>().unwrap()),
                num_b: None,
                op: Type::Append,
            }
        }
    }
    fn replace(&self, prev_num: i32) -> i32 {
        prev_num
            .to_string()
            .replace(
                &self.num_a.unwrap().to_string(),
                &self.num_b.unwrap().to_string(),
            )
            .parse()
            .unwrap()
    }
    fn oct(&self, prev_num: i32) -> i32 {
        // 0 - 7
        // let mut prev_num_str = prev_num.to_string();
        // i32::from_str_radix(prev_num_str.trim(), 8).unwrap()
        format!("{:o}", prev_num).parse::<i32>().unwrap()
    }
    fn bksp(&self, prev_num: i32) -> i32 {
        let mut prev_num_str = prev_num.to_string();
        prev_num_str.pop();
        // println!("{} {}", prev_num, prev_num_str);
        return prev_num_str.trim().parse().unwrap_or(0);
    }
    // fn parse(&self, inp: String) -> Type {
    //   Type::Append
    // }
    fn operation(&self, prev_num: i32) -> i32 {
        match self.op {
            Type::Append => prev_num * 10 + self.num_a.unwrap() as i32,
            Type::Mult => prev_num * self.num_a.unwrap() as i32,
            Type::Div => prev_num / self.num_a.unwrap() as i32,
            Type::Replace => self.replace(prev_num),
            Type::Oct => self.oct(prev_num),
            Type::Bksp => self.bksp(prev_num),
        }
    }
}
// \[(\*|(\w)*|(\d)*\]
fn common(input: String) -> Vec<Element> {
    let re = Regex::new(r" ").unwrap();
    re.split(input.as_str())
        .map(|x| {
            let new: &str = &x[1..x.len() - 1];
            let mut e: Element = Element::new(String::from(new));
            e
        })
        .collect::<Vec<Element>>()
}
fn part_1(input: String) -> i32 {
    // parse input in a sane way
    // find potential starting pionts (numbers that change the input from 0 to something else like append and change)
    // find all possible combinations save number
    let parsed_input = common(input);
    let mut set: HashSet<i32> = HashSet::new();
    for first in &parsed_input {
        for second in &parsed_input {
            for third in &parsed_input {
                let one = first.operation(0);
                let two = second.operation(one);
                let three = third.operation(two);
                set.insert(three);
            }
        }
    }

    return set.iter().fold(0, |acc, x| -> i32 { x + acc });
}
// // memoization part becoems start_idx, current_sum -> total_sum
// fn recurse(input: &Vec<Element>, seen: &mut HashSet<i32>, start_idx: i32, current_val: i32) {
//     let length = input.len() as i32;

//     for idx in 0..length as i32 {
//         // take
//         let sum_if_taken = input.get(idx as usize).unwrap().operation(current_val);
//         seen.insert(current_val);
//         if sum_if_taken < 10000 {
//             seen.insert(sum_if_taken);
//             // returns what the sum would be if the operation was taken and the sum was valid.
//             recurse(input, seen, start_idx + 1, sum_if_taken);
//         }
//         // not take
//         recurse(input, seen, start_idx + 1, current_val);
//     }
//     // return seen.iter().fold(0, |acc, x| -> i32 { x + acc });
// }
fn permute_with_repeats(input: &Vec<Element>, current_sum: i32, seen: &mut HashSet<i32>) -> i32 {
    //  this base case enver works
    // end of possible permuation so we return the operation sum
    // another stopping condition is if value doesn't change after applying it
    seen.insert(current_sum);
    let mut ans = current_sum;
    for i in input {
        // take it first, and then pass input without any chagnes
        let take_sum = i.operation(current_sum);
        if take_sum < 10000 && !seen.contains(&take_sum) {
            permute_with_repeats(input, take_sum, seen);
            ans += take_sum;
        }
    }

    ans
}
fn part_2(input: String) -> i32 {
    let parsed_input = common(input);
    // at most 4 digits
    // largest nubmer is 9999
    // does nothing if exceeds
    // if i thought of current_val as the current sum of unique operations
    let mut seen: HashSet<i32> = HashSet::new();
    let current_sum = 0;
    permute_with_repeats(&parsed_input, current_sum, &mut seen);
    // divide/bksp could bring it back down so we have to exhaust all possible combinatioons
    // recursion without memoization first
    // its nto 2^n.
    // ito's len ^ infinite
    // which of the next 6 ones can I take?
    // all permuations problem, simply also exit when it sum is >
    return seen.iter().fold(0, |acc: i32, x| -> i32 { x + acc });
}
pub fn driver() {
    let ans = part_1(utils::return_lines()[0].clone());
    println!("part 1: {}", ans);
    let ans2 = part_2(utils::return_lines()[0].clone());
    println!("part 2: {}", ans2);
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports everything from above module
    #[test]
    fn five_1() {
        let ex = String::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(part_1(ex), 4268);
    }

    #[test]
    fn five_2() {
        let ex = String::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(part_2(ex), 35332647);
    }
}
