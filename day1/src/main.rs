use std::{
    fs::File,
    io::{BufRead, BufReader},
};
fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let input: Vec<String> = reader.lines().map_while(Result::ok).collect();
    let count_zero_position = solve2(input);
    println!("{}", count_zero_position);
}

fn solve2(input: Vec<String>) -> i32 {
    let mut count_zero_position = 0;
    let mut current_position = 50;

    for line in input {
        let old_position = current_position;

        let (dir, num) = line.split_at(1);

        let value: i32 = num.parse().map_err(|_| "invalid number").unwrap();
        let mut ticks = 0;

        current_position = match dir {
            "L" => current_position - value,
            "R" => current_position + value,
            _ => panic!("invalid direction"),
        };

        if current_position >= 100 {
            let offset = current_position / 100;
            current_position = current_position - offset * 100;
            ticks += offset;
        } else if current_position < 0 {
            let mut offset = (current_position / 100).abs() + 1;
            current_position = current_position + offset * 100;
            if current_position == 100 {
                current_position = 0;
            }
            if old_position == 0 {
                offset -= 1;
            }
            ticks += offset;
        } else if current_position == 0 {
            // no wrapping
            ticks += 1;
        }

        if current_position == 100 {
            panic!("position cannot be exactly 100");
        }

        if old_position == 0 || current_position == 0 {
            // print!(
            //     "Processing line: {}, Old Position: {} -> ",
            //     line, old_position
            // );
            // println!("New position: {}, Ticks: {}", current_position, ticks);
        }

        count_zero_position += ticks;
    }

    count_zero_position
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_l150_should_be_2() {
        let result = solve2(Vec::from([String::from("L150")]));
        assert_eq!(result, 2);
    }

    #[test]
    fn test_r150_should_be_2() {
        let result = solve2(Vec::from([String::from("R150")]));
        assert_eq!(result, 2);
    }

    #[test]
    fn test_r_start_at_0() {
        let result = solve2(Vec::from([String::from("L50"), String::from("R100")]));
        assert_eq!(result, 2);
    }

    #[test]
    fn test_l_start_at_0() {
        let result = solve2(Vec::from([String::from("L50"), String::from("L100")]));
        assert_eq!(result, 2);
    }

    #[test]
    fn test_100() {
        let result = solve2(Vec::from([String::from("L100"), String::from("R50")]));
        assert_eq!(result, 2);
    }

    #[test]
    fn test_example_part_two() {
        let result = solve2(Vec::from([
            String::from("L68"),
            String::from("L30"),
            String::from("R48"),
            String::from("L5"),
            String::from("R60"),
            String::from("L55"),
            String::from("L1"),
            String::from("L99"),
            String::from("R14"),
            String::from("L82"),
        ]));
        assert_eq!(result, 6);
    }
}
