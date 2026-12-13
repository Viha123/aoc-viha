use std::env;
mod utils;
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
pub static EXAMPLE_FILE: &str = "input/example.txt";
pub static INPUT_FILE: &str = "input/input.txt";
fn main() {
    println!("Hello, Advent of Code 2026, welcome to the games");
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        match args[1].parse::<i32>().unwrap() {
            1 => day1::driver(),
            2 => day2::driver(),
            3 => day3::driver(),
            4 => day4::driver(),
            5 => day5::driver(),
            6 => day6::driver(),
            7 => day7::driver(),
            _ => println!("DNE :("),
        }
    }
}
