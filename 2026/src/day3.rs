use std::{ops::Index, println};

use crate::utils;
use std::collections::HashSet;
use std::{assert_eq, mem};

fn calculate_squares(input: Vec<String>) -> u32 {
    // brute force
    let inp: Vec<Vec<char>> = input
        .clone()
        .into_iter()
        .map(|x| x.chars().collect())
        .collect::<Vec<Vec<char>>>();
    let height = input.len();
    let width = input[0].len();
    let max_square: usize = std::cmp::min(height, width);
    let mut num_squares = 0;
    for x in 0..width {
        for y in 0..height {
            for s in 1..max_square {
                // check bounds first
                if y + s < height && x + s < width {
                    if inp[y][x] == '#'
                        && inp[y][x + s] == '#'
                        && inp[y + s][x] == '#'
                        && inp[y + s][x + s] == '#'
                    {
                        num_squares += 1
                    }
                }
            }
        }
    }
    num_squares
}
fn rotate(point: &mut (i32, i32), slope: &mut (i32, i32)) {
    // return new point and new slope
    point.0 += slope.0;
    point.1 += slope.1;
    mem::swap(&mut slope.0, &mut slope.1);
    slope.0 *= -1;
}
fn any_rot(input: Vec<String>) -> u32 {
    // has to do with slope
    // map with tuples of points
    // for each  map point, get all slopes, chekc if that slope is existent,
    // if true, then flip slope signs to go right.
    // example:
    // .#...
    // ....#
    // .....
    // #....
    // ...#.
    // dx = 4, dy = 1
    // then: dx = -1, dy = 4 (swap, multiply dx by -1)
    // then: dx = -4, dy = -1 (swap, multiple dx by -1)
    // then dx = 1, dy = -4  (swap, mutiply dx by -1)
    // all possible slopes are all change x / change in y
    // k  = num trees
    // O(k*N2)
    let inp: Vec<Vec<char>> = input
        .clone()
        .into_iter()
        .map(|x| x.chars().collect())
        .collect::<Vec<Vec<char>>>();
    let mut map: HashSet<(i32, i32)> = HashSet::new(); // (x,y)
    let height = input.len();
    let width = input[0].len();
    for y in 0..height {
        for x in 0..width {
            if inp[y][x] == '#' {
                map.insert((x.try_into().unwrap(), y.try_into().unwrap()));
            }
        }
    }
    let mut ans = 0;
    for point in map.clone() {
        for dx in 1..width {
            for dy in 0..height {
                let mut p = point;
                let mut slope: (i32, i32) = (dx.try_into().unwrap(), dy.try_into().unwrap());
                rotate(&mut p, &mut slope);
                let mut i: i32 = 0;
                while i < 3 && map.contains(&p){
                  rotate(&mut p, &mut slope);
                  i += 1;
                  if i == 3 {
                    ans += 1
                  }
                }
            }
        }
    }
    ans
}
pub fn driver() {
    let ans = calculate_squares(utils::return_lines().clone());
    let ans2 = any_rot(utils::return_lines().clone());
    println!("{ans}");
    println!("{ans2}");
}

#[cfg(test)]
mod tests {
    use std::assert_eq;
    fn get_vec(input: String) -> Vec<String> {
        input
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<String>>()
    }
    use super::*; // Imports everything from above module
    #[test]
    fn test_cases_p1() {
        let op1: String = String::from(
            ".....
            .....
            .##..
            .##..
            .....",
        );
        let op2: String = String::from(
            "#..#
            .##.
            .##.
            #..#",
        );
        let op3: String = String::from(
            "#####
            #####
            #####
            #####
            #####",
        );
        assert_eq!(calculate_squares(get_vec(op1)), 1);
        assert_eq!(calculate_squares(get_vec(op2)), 2);
        assert_eq!(calculate_squares(get_vec(op3)), 30);
    }

    #[test]
    fn current() {
        let op1: String = String::from(
            "....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....",
        );
        let op2: String = String::from(
            "..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..",
        );
        let op3 = String::from(
            "#######
            #######
            #######
            #######
            #######
            #######
            #######",
        );
        let op2_5 = String::from(
            "#...#..
          .......
          ..#...#
          .......
          #...#..
          .......
          ..#...#",
        );
        // assert_eq!(any_rot(get_vec(op1)), 1);
        // assert_eq!(any_rot(get_vec(op2_5)), 2);
        // assert_eq!(any_rot(get_vec(op2)), 6);
        assert_eq!(any_rot(get_vec(op3)), 196);
    }
}
