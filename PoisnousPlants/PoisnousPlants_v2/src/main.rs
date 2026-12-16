
use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

fn poisonousPlants(p: &[i32]) -> i32 {
    let mut stack: Vec<i32> = Vec::new();
    let mut death_days: Vec<i32> = Vec::new();

    let mut max_days = 0;

    for &current in p {
        let mut days = 0;

        while let Some(&top) = stack.last() {
            if top >= current {
                let last_day = death_days.pop().unwrap();
                days = days.max(last_day);
                stack.pop();
            } else {
                break;
            }
        }

        if stack.is_empty() {
            days = 0;
        } else {
            days += 1;
        }

        stack.push(current);
        death_days.push(days);

        max_days = max_days.max(days);
    }

    max_days
}
fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();

    let n = stdin_iterator.next().unwrap().unwrap().trim().parse::<i32>().unwrap();

    let p: Vec<i32> = stdin_iterator.next().unwrap().unwrap()
        .trim_end()
        .split(' ')
        .map(|s| s.to_string().parse::<i32>().unwrap())
        .collect();

    let result = poisonousPlants(&p);

    writeln!(&mut fptr, "{}", result).ok();
}