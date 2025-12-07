#![allow(unused)]
use std::fs::read_to_string;

fn main() {
    // let input = read_to_string("short_input.txt").unwrap();
    let input = read_to_string("input.txt").unwrap();
    print!("Part 1 ");
    part1(&input);
    print!("Part 2 ");
    part2(&input);
}

fn part1(input: &String) {
    let mut indic: i32 = 50;
    let mut zeros: i32 = 0;
    for line in input.lines() {
        let rest = &line[1..].parse::<i32>().unwrap();
        match line.chars().next() {
            Some('R') => indic += rest,
            Some('L') => indic -= rest,
            _ => panic!(),
        };
        if indic % 100 == 0 {zeros += 1}
    }
    println!("Answer = {zeros}");
}

fn part2(input: &String) {
    let mut indic: i32 = 50;
    let mut zeros: i32 = 0;

    for line in input.lines() {
        let rest = &line[1..].parse::<i32>().unwrap();
        let prev_indic = indic.is_negative();
        match line.chars().next() {
            Some('R') => {
                indic += rest;
                zeros += indic / 100;
            }
            Some('L') => {
                zeros += ((100 - indic) % 100 + rest) / 100;
                indic -= rest;
            }
            _ => panic!(),
        };
        // Normalize
        indic %= 100;
        if indic < 0 { indic = 100 + indic }
    }
    println!("Answer = {zeros}");
}
