use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let batteries: Vec<Vec<u8>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            line.chars()
                .filter_map(|c| c.to_digit(10).map(|d| d as u8))
                .collect()
        })
        .collect();

    let invalid_ids_count = solve1(&batteries);
    println!("Part 1: {}", invalid_ids_count);

    let invalid_ids_count_2 = solve2(&batteries);
    println!("Part 2: {}", invalid_ids_count_2);
}

fn solve1(batteries: &Vec<Vec<u8>>) -> u64 {
    let mut max: Vec<u8> = Vec::new();

    for battery in batteries.iter() {
        let mut max_1 = 0;
        let mut max_index_1 = -1;

        // find max digit, skip last digit
        for (i, &value) in battery.iter().enumerate().take(battery.len() - 1) {
            if value > max_1 {
                max_1 = value;
                max_index_1 = i as i32;
            }
        }

        let mut max_2 = 0;

        for &value in battery.iter().skip(max_index_1 as usize + 1) {
            if value > max_2 {
                max_2 = value;
            }
        }
        max.push(max_1 * 10 + max_2);
    }
    max.iter().map(|&b| b as u64).sum()
}

fn solve2(batteries: &Vec<Vec<u8>>) -> u64 {
    let mut max: Vec<u64> = Vec::new();

    for battery in batteries.iter() {
        let mut max_digits: Vec<u64> = Vec::new();
        let mut max_index = 0;

        for decimal_place in (0..12).rev() {
            let mut max_value = 0;

            let to_take = battery.len() - max_index - decimal_place;
            for (i, &value) in battery.iter().enumerate().skip(max_index).take(to_take) {
                if value > max_value {
                    max_index = i + 1;
                    max_value = value;
                }
            }
            max_digits.push(max_value as u64);
        }
        println!("{:?}", max_digits);
        let battery_value = max_digits.iter().fold(0, |acc, &digit| acc * 10 + digit);

        max.push(battery_value);
    }
    max.iter().map(|&b| b as u64).sum()
}
