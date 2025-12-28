use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let reader = BufReader::new(File::open("day7/input.txt").unwrap());

    let mut grid: Vec<Vec<char>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.chars().collect())
        .collect();

    let res2 = solve2(&grid);
    let res1 = solve1(&mut grid);

    println!("Result 1: {}", res1);
    println!("Result 2: {}", res2);
}

fn solve1(grid: &mut Vec<Vec<char>>) -> u32 {
    let mut count = 0;

    loop {
        let mut modified = false;
        for r in 0..grid.len() {
            for c in 0..grid[r].len() {
                if grid[r][c] == 'S' || grid[r][c] == '|' {
                    if r >= grid.len() - 1 {
                        // TODO: do not iterate
                        break;
                    }
                    // propagte below
                    if grid[r + 1][c] == '.' {
                        modified = true;
                        grid[r + 1][c] = '|';
                    }
                    // split left/right
                    if grid[r + 1][c] == '^' {
                        let mut is_split = false;
                        if c > 0 && grid[r + 1][c - 1] == '.' {
                            is_split = true;
                            modified = true;
                            grid[r + 1][c - 1] = '|';
                        }
                        if c < grid[r].len() - 1 && grid[r + 1][c + 1] == '.' {
                            is_split = true;
                            modified = true;
                            grid[r + 1][c + 1] = '|';
                        }
                        if is_split {
                            count += 1;
                        }
                    }
                }
            }
        }

        if !modified {
            break;
        }
    }

    count
}

fn solve2(grid: &Vec<Vec<char>>) -> u64 {
    let mut beam_count: Vec<Vec<u64>> = vec![vec![0; grid[0].len()]; grid.len()];

    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            match grid[r][c] {
                'S' => beam_count[r][c] = 1,
                '.' => {
                    if r > 0 {
                        beam_count[r][c] += beam_count[r - 1][c];
                    }
                }
                '^' => {
                    if r > 0 {
                        if c > 0 {
                            beam_count[r][c - 1] += beam_count[r - 1][c];
                        }

                        if c < grid[r].len() - 1 {
                            beam_count[r][c + 1] += beam_count[r - 1][c];
                        }
                    }
                }
                ch => panic!("Unexpected character: '{}'", ch),
            }
        }
    }
    beam_count.last().unwrap().iter().sum::<u64>()
}
