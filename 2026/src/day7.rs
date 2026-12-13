use std::{collections::HashMap, println};

use regex::Regex;

use crate::utils;

fn parse(input: &Vec<String>) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    for line in input {
        let split = line.split_once(" ").unwrap();
        map.insert(split.0.to_owned(), split.1.to_owned());
    }
    map
}
#[derive(PartialEq)]
enum Type {
    BASE,
    FROM,
    BETWEEN,
}

fn get_type(current_value: &String) -> Type {
    if current_value.contains("at") {
        return Type::BASE;
    } else if current_value.contains("between") {
        return Type::BETWEEN;
    }
    return Type::FROM;
}
// add test for this
fn parse_base(current_value: &String) -> (i32, i32) {
    let first_split = current_value.split_once(",").unwrap();
    let xnum = first_split
        .0
        .split(" ")
        .collect::<Vec<&str>>()
        .last()
        .unwrap()
        .parse::<i32>()
        .unwrap();
    let ynum = first_split.1.parse::<i32>().unwrap();
    (xnum, ynum)
}
// returns from x key, and point
fn parse_from(current_value: &String) -> (String, (i32, i32)) {
    let re = Regex::new(r"is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();

    let (_, [x, y, relative]): (&str, [&str; 3]) =
        re.captures(current_value).unwrap().extract();

    return (
        relative.to_owned(),
        (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()),
    );
}
fn parse_between(current_value: &String) -> (String, String) {
    let re = Regex::new(r"is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let (_, [a, b]): (&str, [&str; 2]) = re.captures(current_value).unwrap().extract();
    return (a.to_owned(), b.to_owned());
}
fn recurse(map: &HashMap<String, String>, current_key: &String) -> (i32, i32) {
    // CHECK BASE CASE
    let current_value = map.get(current_key).unwrap();
    if get_type(current_value) == Type::BASE {
        return parse_base(current_value);
    } else if get_type(current_value) == Type::BETWEEN {
        let (a, b) = parse_between(current_value);
        let a_ans = recurse(map, &a);
        let b_ans = recurse(map, &b);
        return ((a_ans.0 + b_ans.0) / 2, (a_ans.1 + b_ans.1) / 2);
    }

    // IF NOT THEN GO ONE LAYER DEEPER
    let (a, (x, y)) = parse_from(current_value);
    let find_a = recurse(map, &a);

    (find_a.0 + x, find_a.1 + y)
}
fn part1(input: Vec<String>) -> (i32, i32) {
    // find shovel from input
    let map = parse(&input);
    // find SHOWEL
    recurse(&map, &String::from("SHOVEL"))
}
pub fn driver() {
    let ans = part1(utils::return_lines());
    println!("Part1: {} {}", ans.0, ans.1);
}
#[cfg(test)]
mod tests {
    use std::assert_eq;

    use crate::utils;

    use super::*;

    #[test]
    fn seven_1() {
        
        assert_eq!(part1(utils::return_lines()), (10185, 13797));
    }

    #[test]
    fn from_test() {
        let s1 = String::from("B is +17,-161 from A");
        let s2 = String::from("JNDH is +160,-250 from NR");
        assert_eq!(parse_from(&s1), (String::from("A"), (17, -161)));
        assert_eq!(parse_from(&s2), (String::from("NR"), (160, -250)));
    }
    #[test]
    fn base_test() {
        let s1 = String::from("A is at 10606,13707");
        assert_eq!(parse_base(&s1), (10606, 13707));
    }
    #[test]
    fn between_test() {
        let s1 = String::from("SHOVEL is between F and C");
        let s2 = String::from("FVGCD is between HNGJJ and SFR");
        assert_eq!(parse_between(&s1), (String::from("F"), String::from("C")));
        assert_eq!(
            parse_between(&s2),
            (String::from("HNGJJ"), String::from("SFR"))
        );
    }
}
