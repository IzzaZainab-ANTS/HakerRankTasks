
use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

fn poisonousPlants(p: &[i32]) -> i32 {
    let mut plants = p.to_vec();
    let mut days = 0;

    loop {
        let mut survivors: Vec<i32> = Vec::new();
        let mut died = 0;

        survivors.push(plants[0]);

        for i in 1..plants.len() {
            if plants[i] > plants[i - 1] {
                died += 1;
            } else {
                survivors.push(plants[i]);
            }
        }

        if died == 0 {
            break;
        }

        days += 1;
        plants = survivors;
    }

    days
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