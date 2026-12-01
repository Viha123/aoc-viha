use std::io::{self, BufRead, BufReader};
use std::{fs::File, println};
pub fn return_lines() -> Vec<String> {
    let file = File::open(crate::EXAMPLE_FILE);
    let reader: BufReader<File> = BufReader::new(file.unwrap());

    let binding = reader
        .lines()
        .collect::<Result<Vec<String>, io::Error>>()
        .expect("lines");
    return binding
}
