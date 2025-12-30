use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let reader = BufReader::new(File::open("day12/input.txt").unwrap());

    // 40x37: 23 18 33 21 39 22
    let input: Vec<(u32, u32, u32, u32, u32, u32, u32, u32)> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            let (first, rest) = line.split_once(':').unwrap();

            let (width, height) = first.trim().split_once('x').unwrap();
            let width: u32 = width.parse().unwrap();
            let height: u32 = height.parse().unwrap();

            let nums: Vec<u32> = rest
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();

            let [a, b, c, d, e, f] = nums[..] else {
                panic!("Expected exactly 6 numbers");
            };

            (width, height, a, b, c, d, e, f)
        })
        .collect();

    let res1 = solve1(&input);
    println!("Result 1: {}", res1);
}

fn solve1(input: &Vec<(u32, u32, u32, u32, u32, u32, u32, u32)>) -> u32 {
    let mut total = 0;

    for &(width, height, a, b, c, d, e, f) in input.iter() {
        if width * height < a * 7 + b * 7 + c * 6 + d * 7 + e * 7 + f * 5 {
            // println!("cannot fit");
        } else if width * height >= a * 9 + b * 9 + c * 9 + d * 9 + e * 9 + f * 9 {
            total += 1;
            // println!("fits!");
        } else {
            // println!("may fit");
        }
    }

    total
}
