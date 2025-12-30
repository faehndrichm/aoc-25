use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use itertools::Itertools;

use good_lp::*;

#[derive(Debug)]
struct Machine {
    indicator: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    joltages: Vec<usize>, // skip for part 1
}
fn parse_entry(line: &str) -> Machine {
    let parts: Vec<&str> = line.split_whitespace().collect();

    let first = parts.first().expect("Missing first part");
    let last = parts.last().expect("Missing last part");
    let rest = &parts[1..parts.len() - 1]; // middle elements

    let indicator = first
        .trim_matches(|c| c == '[' || c == ']')
        .chars()
        .map(|c| match c {
            '#' => true,
            '.' => false,
            _ => panic!("Invalid character in pattern: {}", c),
        })
        .collect();

    // Last part: numbers in curly braces
    let numbers_str = last.trim_matches(|c| c == '{' || c == '}');
    let voltages: Vec<usize> = numbers_str.split(',').map(|s| s.parse().unwrap()).collect();

    // Middle parts: groups in parentheses
    let buttons: Vec<Vec<usize>> = rest
        .iter()
        .map(|group_str| {
            group_str
                .trim_matches(|c| c == '(' || c == ')')
                .split(',')
                .filter_map(|s| s.trim().parse::<usize>().ok())
                .collect()
        })
        .collect();

    Machine {
        indicator,
        buttons,
        joltages: voltages,
    }
}

fn main() {
    let reader = BufReader::new(File::open("day10/input.txt").unwrap());

    let machines: Vec<Machine> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| parse_entry(&line))
        .collect();

    for machine in machines.iter() {
        println!("{:?}", machine);
    }

    let time1 = std::time::Instant::now();
    let res1 = solve1(&machines);
    println!("Result 1: {} - took {:?}", res1, time1.elapsed());

    let time2 = std::time::Instant::now();
    let res2 = solve2(&machines);
    println!("Result 2: {} - took {:?}", res2, time2.elapsed());
}

fn solve1(machines: &Vec<Machine>) -> u64 {
    let mut total_min = 0;

    // try brute force
    for machine in machines.iter() {
        let min = find_min_fullfill_indicator(machine);
        println!("Min for machine: {}", min);
        total_min += min;
    }

    total_min
}

fn find_min_fullfill_indicator(machine: &Machine) -> u64 {
    for k in 1..=machine.buttons.len() {
        for button_combo in machine.buttons.iter().combinations(k) {
            let mut state = vec![false; machine.indicator.len()];
            for button in button_combo {
                for &pos in button.iter() {
                    if pos < state.len() {
                        state[pos] = !state[pos];
                    }
                }
            }
            if state == machine.indicator {
                return k as u64;
            }
        }
    }
    panic!("No solution found");
}

fn solve2(machines: &Vec<Machine>) -> u64 {
    let mut total_min = 0;

    for machine in machines.iter() {
        let mut problem = ProblemVariables::new();

        let vars = vec![variable().integer().min(0); machine.buttons.len()];

        let x: Vec<Variable> = problem.add_all(vars);

        let objective: Expression = x.iter().sum();
        let mut model = problem.minimise(objective).using(default_solver);

        for (i, &joltage) in machine.joltages.iter().enumerate() {
            let y = joltage as i32;
            let mut combined_expr: Expression = Expression::from(0.0);
            for (j, button) in machine.buttons.iter().enumerate() {
                if button.contains(&i) {
                    combined_expr = combined_expr + x[j];
                }
            }

            model = model.with(combined_expr.eq(y));
        }

        let solution = model.solve().unwrap();
        let mut min = 0;

        for i in 0..x.len() {
            min += solution.value(x[i]) as u64;
        }

        total_min += min;
    }

    total_min
}
