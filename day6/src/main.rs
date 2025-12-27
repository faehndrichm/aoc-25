use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::SystemTime,
};

fn main() {
    let start = SystemTime::now();

    let reader = BufReader::new(File::open("input.txt").unwrap());
    let lines: Vec<String> = reader.lines().map(Result::unwrap).collect();

    let mut numbers: Vec<Vec<u64>> = Vec::new();
    let mut ops: Vec<&str> = Vec::new();

    let mut numbers2: Vec<Vec<u64>> = Vec::new();

    if let Some((last, rest)) = lines.split_last() {
        numbers = rest
            .iter()
            .map(|line| {
                line.split_whitespace()
                    .map(|n| n.parse::<u64>().unwrap())
                    .collect()
            })
            .collect();

        ops = last.split_whitespace().map(|s| s).collect();

        let grid: Vec<Vec<char>> = rest.iter().map(|l| l.chars().collect()).collect();
        let cols = grid[0].len();

        let mut num_col = Vec::new();

        for c in 0..cols {
            let value = grid[0..=3]
                .iter()
                .map(|row| row[c])
                .collect::<String>()
                .trim()
                .parse::<u64>();

            if let Ok(v) = value {
                num_col.push(v);
            } else {
                numbers2.push(num_col);
                num_col = Vec::new();
            }
        }
        numbers2.push(num_col);
    }

    println!("{:?}", numbers);
    println!("{:?}", numbers2);

    let res1 = solve1(&numbers, &ops);
    let res2 = solve2(&numbers2, &ops);

    println!("Result 1: {}", res1);
    println!("Result 2: {}", res2);

    let duration = start.elapsed().unwrap();
    println!("Time elapsed: {:?}", duration);
}

fn solve1(numbers: &Vec<Vec<u64>>, ops: &Vec<&str>) -> u64 {
    let n_cols = numbers[0].len();

    (0..n_cols)
        .map(|col| {
            let column: Vec<u64> = numbers.iter().map(|row| row[col]).collect();
            let x = match ops[col] {
                "+" => column.iter().sum::<u64>(),
                "*" => column.iter().product::<u64>(), // watch for overflow
                _ => panic!("invalid operator"),
            };
            x
        })
        .sum()
}

fn solve2(numbers: &Vec<Vec<u64>>, ops: &Vec<&str>) -> u64 {
    numbers
        .iter()
        .zip(ops)
        .map(|(nums, &op)| match op {
            "+" => nums.iter().sum::<u64>(),
            "*" => nums.iter().product::<u64>(), // watch for overflow
            _ => panic!("invalid operator"),
        })
        .sum()
}
