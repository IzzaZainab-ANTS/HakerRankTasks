use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

/*
 * Complete the 'andXorOr' function below.
 *
 * The function is expected to return an INTEGER.
 * The function accepts INTEGER_ARRAY a as parameter.
 */
fn andXorOr(a: &[i32]) -> i32 {
    let mut stack: Vec<i32> = Vec::new();
    let mut max_xor = 0;

    for &current in a {
        while let Some(&top) = stack.last() {
            if top > current {
                max_xor = max_xor.max(top ^ current);
                stack.pop();
            } else {
                break;
            }
        }

        if let Some(&top) = stack.last() {
            max_xor = max_xor.max(top ^ current);
        }

        stack.push(current);
    }

    max_xor
}
fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();

    let _a_count = stdin_iterator.next().unwrap().unwrap().trim().parse::<i32>().unwrap();

    let a: Vec<i32> = stdin_iterator.next().unwrap().unwrap()
        .trim_end()
        .split(' ')
        .map(|s| s.to_string().parse::<i32>().unwrap())
        .collect();

    let result = andXorOr(&a);

    writeln!(&mut fptr, "{}", result).ok();
}
