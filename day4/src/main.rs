use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::SystemTime,
};

fn main() {
    let start = SystemTime::now();

    let reader = BufReader::new(File::open("input.txt").unwrap());

    let mut field: Vec<Vec<char>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.chars().collect())
        .collect();

    let roll_count = solve1(&field);
    let res2 = solve2(&mut field);

    println!("Result 1: {}", roll_count);
    println!("Result 2: {}", res2);

    let duration = start.elapsed().unwrap();
    println!("Time elapsed: {:?}", duration);
}

fn solve1(field: &Vec<Vec<char>>) -> u32 {
    let mut count = 0;

    for r in 0..field.len() {
        for c in 0..field[r].len() {
            let adj_count = get_neighbors_count(r, c, field);

            if field[r][c] == '@' && adj_count < 4 {
                count += 1;
            }
        }
    }

    count
}

fn solve2(field: &mut Vec<Vec<char>>) -> u32 {
    let mut total_count = 0;

    loop {
        let mut count = 0;

        let mut remove_idxs = Vec::new();

        for r in 0..field.len() {
            for c in 0..field[r].len() {
                let adj_count = get_neighbors_count(r, c, field);

                if field[r][c] == '@' && adj_count < 4 {
                    count += 1;
                    remove_idxs.push((r, c));
                }
            }
        }

        if count == 0 {
            break;
        }

        total_count += count;

        for (r, c) in remove_idxs {
            field[r][c] = '.';
        }
    }

    total_count
}

fn get_neighbors_count(r: usize, c: usize, field: &Vec<Vec<char>>) -> usize {
    const NEIGHBORS: [(i32, i32); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    NEIGHBORS
        .iter()
        .map(|&(dr, dc)| (r as i32 + dr, c as i32 + dc))
        .filter(|&(nr, nc)| {
            nr >= 0
                && nr < field.len() as i32
                && nc >= 0
                && nc < field[0].len() as i32
                && field[nr as usize][nc as usize] == '@'
        })
        .count()
}
