use crate::utils;
use regex::Regex;
use std::collections::HashSet;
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
        prev_num.to_string().replace(&self.num_a.unwrap().to_string(), &self.num_b.unwrap().to_string()).parse().unwrap()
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
fn part_1(input: String) -> i32 {
    // parse input in a sane way
    // find potential starting pionts (numbers that change the input from 0 to something else like append and change)
    // find all possible combinations save number
    let re = Regex::new(r" ").unwrap();
    println!("hYE im here");
    let parsedInput: Vec<Element> = re
        .split(input.as_str())
        .map(|x| {
            let new: &str = &x[1..x.len() - 1];
            let mut e: Element = Element::new(String::from(new));
            e
        })
        .collect::<Vec<Element>>();
    let mut set: HashSet<i32> = HashSet::new();
    for first in &parsedInput {
        for second in &parsedInput {
            for third in &parsedInput {
                let one = first.operation(0);
                let two = second.operation(one);
                let three = third.operation(two);
                set.insert(three);
                if three == 171 {
                    // format!("ops: {:?} {:?} {:?}", one.op, two.op, three.op);
                    println!("we are at 171 {} {} {}", one, two, three);
                }
            }
        }
    }

    return set.iter().fold(0, |acc, x| -> i32 {
        println!("x: {}, prev: {}", x, acc);
        x + acc
    });
}

pub fn driver() {
    let ans = part_1(utils::return_lines()[0].clone());
    println!("part 1: {}", ans);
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
}
