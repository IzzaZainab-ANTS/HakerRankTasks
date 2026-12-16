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
    let n = a.len();
    let mut max_xor = 0;

    for l in 0..n {
        let mut smallest = i32::MAX;
        let mut second_smallest = i32::MAX;

        for r in l..n {
            let current = a[r];

            if current < smallest {
                second_smallest = smallest;
                smallest = current;
            } else if current < second_smallest {
                second_smallest = current;
            }

            if r > l {
                let result = smallest ^ second_smallest;

                if result > max_xor {
                    max_xor = result;
                }
            }
        }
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
