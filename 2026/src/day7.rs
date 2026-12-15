use std::collections::HashSet;
use std::{collections::HashMap, hash::Hash, println, sync::Arc};

use regex::Regex;
use std::fs::File;
use std::io::{self, Write};

use crate::utils;
use std::ops::ControlFlow;
fn parse(input: &Vec<String>) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut counter: HashMap<String, i32> = HashMap::new();
    for line in input {
        let split = line.split_once(" ").unwrap();
        if map.contains_key(split.0) {
            // increment counter
            *counter.entry(split.0.to_owned()).or_insert(1) += 1;
            let together = format!("{}{}", split.0, counter.get(split.0).unwrap().to_string());
            map.insert(together, split.1.to_owned());
        } else {
            map.insert(split.0.to_owned(), split.1.to_owned());
        }
    }
    let mut file: File = File::create("map7b.txt").expect("cannot make file");

    writeln!(file, "The answer is {:#?}", map).unwrap();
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

    let (_, [x, y, relative]): (&str, [&str; 3]) = re.captures(current_value).unwrap().extract();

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

fn is_same(a: &String, b: &String) -> bool {
    if a.starts_with(b) && a.ends_with(|ch| ch > '0' && ch < '9') {
        return true;
    } else if b.starts_with(a) && b.ends_with(|ch| ch > '0' && ch < '9') {
        return true;
    }
    false
}
fn recurse(map: &HashMap<String, String>, current_key: &String) -> Option<(i32, i32)> {
    // CHECK BASE CASE
    // println!("Current KEY: {current_key}");
    if map.contains_key(current_key) {
        let current_value = map.get(current_key).unwrap();
        if get_type(current_value) == Type::BASE {
            return Some(parse_base(current_value));
        } else if get_type(current_value) == Type::BETWEEN {
            let (a, b) = parse_between(current_value);
            let a_ans = recurse(map, &a)?;
            let b_ans = recurse(map, &b)?;
            return Some((a_ans.0 + b_ans.0 / 2, (a_ans.1 + b_ans.1) / 2));
        }

        // IF NOT THEN GO ONE LAYER DEEPER
        let (a, (x, y)) = parse_from(current_value);
        let find_a = recurse(map, &a)?;

        return Some((find_a.0 + x, find_a.1 + y));
    }
    None
}
fn part1(input: Vec<String>) -> (i32, i32) {
    // find shovel from input
    let map = parse(&input);
    // find SHOWEL
    recurse(&map, &String::from("SHOVEL")).unwrap()
}
fn part2(input: Vec<String>) -> (i32, i32) {
    // find shovel from input
    let map = parse(&input);
    // find "X is +34,+31 from MWK"
    // turns out "MWK" has no key
    // find where MWK is
    // the only other MWK mentioned is: FJP is -260,+233 from MWK
    // if you hit a deadend, then mark that line that is a deadend as info we require
    // keep going until we have all info, then we print it out and see if there is anythign we can do from there
    // hand traced this:
    // X = (a, b) from MWK
    // FJP = (a, b) from MWK
    // FJP = (a, b) from FVGCD (if I can reliably find FVGCD then I can back trace from there)
    // result: FVGCD eventually leads to PJDKJ which is another unknown.
    // there are knowns and there are unknowns.
    // list out all unkowns, and list out all knowns.
    let mut knowns: HashMap<String, (i32, i32)> = HashMap::new();
    let mut unknowns: HashSet<String> = HashSet::new();
    for (key, value) in &map {
        let val: (i32, i32) = recurse(&map, &key).unwrap_or_else(|| -> (i32, i32) {
            unknowns.insert(key.clone());
            (-1, -1)
        });
        if val != (-1, -1) {
            knowns.insert(key.clone(), val);
        }
    }
    // for all knowns, check if the same one is in unknowns, then you can delete it
    for item in &knowns {
    }

    println!("knowns: {:?}", knowns);
    println!("unkowns: {:?}", unknowns);
    println!(
        "Knowns Len: {}, Unkowns Len: {}",
        knowns.len(),
        unknowns.len()
    );

    // there are a lot of variables that were not keys, and therefore are automatically unknows also.
    // some variables are equal to each other:
    // example CMCMTW is between WGGTV and RDDG and QDJ is between WGGTV and RDDG, and in this case we don't really care what WGGTP and RDDG are we can just cancel them out. I think?

    (-1, -1)
}
pub fn driver() {
    // let ans = part1(utils::return_lines());
    // println!("Part1: {} {}", ans.0, ans.1);
    let ans2 = part2(utils::return_lines());
    println!("Part2: {} {}", ans2.0, ans2.1);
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

    #[test]
    fn data_test1() {
        let map = parse(&utils::return_lines());

        // VKJJ = QDJ = CMCMTW
        // VKJJ is a known!! but my computer says it is unknown so lets verify that
        let ans = recurse(&map, &String::from("VKJJ"))
            .expect("this should be a known actually if it isn't then you fucked up");
        // aah this fails because a map can have only one value
        println!("hey: {} {}", ans.0, ans.1);
        // here we got lucky becuase this is the first one
        assert_eq!(ans, (15114, 12771));
        // we no longer have a VKJJ, it must be a starts with.
        // function that says is same.
    }
    #[test]
    fn test_is_same() {
        let str1 = "VKJJ";
        let str2 = "VKJJ2";
        let str3 = "VKJJSOMETHIGNELSE";
        assert_eq!(is_same(&str1.to_owned(), &str2.to_owned()), true);
        assert_eq!(is_same(&str1.to_owned(), &str3.to_owned()), false);
    }
    // I think I need this library
    // https://docs.rs/nalgebra/latest/nalgebra/linalg/struct.LU.html
}
