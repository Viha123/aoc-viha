use std::fmt::Display;
use std::io::{self, BufRead, BufReader};
use std::{fs::File, println};
pub fn return_lines() -> Vec<String> {
    let file = File::open(crate::EXAMPLE_FILE);
    let reader: BufReader<File> = BufReader::new(file.unwrap());

    let binding = reader
        .lines()
        .collect::<Result<Vec<String>, io::Error>>()
        .expect("lines");
    return binding;
}

pub fn get_vec_from_string(input: String) -> Vec<String> {
    input
        .split_whitespace()
        .map(String::from)
        .collect::<Vec<String>>()
}
// the way this should be used is that once you parse the inptus
// and get array of Strings as your lines
// you an choose what type you want your 2d array to be
// chars, string, String, or i32 or whatever
pub fn parse_grid<T, F>(input: Vec<String>, mut mapper: F) -> Vec<Vec<T>>
where
    F: FnMut(char) -> T,
{
    input
        .into_iter()
        .map(|x| x.chars().map(&mut mapper).collect())
        .collect()
}

