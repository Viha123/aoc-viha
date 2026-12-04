use core::num;
use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
    println,
};

use crate::utils;
fn num_unique_letters(input: &String) -> usize {
    let mut seen: HashSet<char> = HashSet::new();
    for c in input.chars() {
        if c != '?' {
            seen.insert(c);
        }
    }
    seen.len()
}
fn barcode_instructions(input: Vec<String>) -> usize {
    // thoughts
    // greedily we should choose a string only consists of the current input
    // figure out in which order they can repeat
    // rgbrgbrgbr -> rgb (repeats)
    // ?rv -> vr (vrv)
    // o??v???y -> ovyvo (5) -> ovyvoovyvo (this looks tricky)
    // ??b????? -> b
    // ??? -> 1
    // observations: min amount of letters is the number of unique letters we have in that string
    // min instruction though can be less than that.
    // max letters: number of question marks?

    // figured out MOD

    let mut ans = 0;
    println!("{:?}", input);
    for inp in &input {
        let min = num_unique_letters(inp);
        if min == 0 {
            ans += 1;
            continue;
        }
        let max = inp.len();
        let mut found = false;
        for modulo in min..max {
            let mut map: HashMap<usize, char> = HashMap::new();
            let mut has_broken = false;
            if !has_broken {
                for (idx, letter) in inp.chars().enumerate() {
                    let option = idx % modulo;
                    if letter != '?' {
                        if map.contains_key(&option) && *map.get(&option).unwrap() != letter {
                            has_broken = true;
                            break;
                        } else {
                            map.insert(option, letter);
                        }
                    }
                }
            }
            if !has_broken {
                println!("str: {} best: {}", inp, modulo);
                ans += modulo;
                found = true;
                break; // found best 
            }
        }
        if !found {
            ans += max;
        }
    }
    ans
}
fn p2(input: String) {
    
}
pub fn driver() {
    // let ans = barcode_instructions(utils::return_lines());
    // println!("part 1: {}", ans);
    let ans2 = barcode_instructions(vec![utils::return_lines().join("")]);
    println!("part 2: {}", ans2);
    

}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*; // Imports everything from above module
    #[test]
    fn four_p1() {
        let input = String::from(
            "rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???",
        );
        let i2 = String::from(
            "rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r"
        );
        let test = String::from("?g?");
        let not_found = String::from("bg??o"); // 2 filler letters
        // 2
        // 2 mod 2 = 0
        // 3 mod 2 = 1
        // 3
        // 2 mod 3 = 2
        // 4 mod 3 = 1
        // 5 mod 3 = 2
        // 4
        // 2 mod 4 = 2
        // 4 mod 4 = 0
        // 5 mod 4 = 1 bbyy
        assert_eq!(barcode_instructions(vec![utils::get_vec_from_string(i2).join("")]), 16);
        assert_eq!(barcode_instructions(utils::get_vec_from_string(test)), 1);
        assert_eq!(
            barcode_instructions(utils::get_vec_from_string(not_found)),
            5
        );
    }
    
}
