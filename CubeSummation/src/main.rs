use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

/*
 * Complete the 'cubeSum' function below.
 *
 * The function is expected to return an INTEGER_ARRAY.
 * The function accepts following parameters:
 *  1. INTEGER n
 *  2. STRING_ARRAY operations
 */
fn cubeSum(n: i32, operations: &[String]) -> Vec<i64> {
    let n = n as usize;

    let mut cube = vec![vec![vec![0i64; n]; n]; n];

    let mut result: Vec<i64> = Vec::new();

    for operation in operations {
        let parts: Vec<&str> = operation.split_whitespace().collect();

        if parts[0] == "UPDATE" {
            let x: usize = parts[1].parse().unwrap();
            let y: usize = parts[2].parse().unwrap();
            let z: usize = parts[3].parse().unwrap();
            let w: i64 = parts[4].parse().unwrap();

            cube[x - 1][y - 1][z - 1] = w;
        }

        else if parts[0] == "QUERY" {
            let x1: usize = parts[1].parse().unwrap();
            let y1: usize = parts[2].parse().unwrap();
            let z1: usize = parts[3].parse().unwrap();

            let x2: usize = parts[4].parse().unwrap();
            let y2: usize = parts[5].parse().unwrap();
            let z2: usize = parts[6].parse().unwrap();

            let mut sum: i64 = 0;

            for x in (x1 - 1)..x2 {
                for y in (y1 - 1)..y2 {
                    for z in (z1 - 1)..z2 {
                        sum += cube[x][y][z];
                    }
                }
            }

            result.push(sum);
        }
    }

    result
}
fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();

    let T = stdin_iterator.next().unwrap().unwrap().trim().parse::<i32>().unwrap();

    for _ in 0..T {
        let first_multiple_input: Vec<String> = stdin_iterator.next().unwrap().unwrap()
            .split(' ')
            .map(|s| s.to_string())
            .collect();

        let matSize = first_multiple_input[0].trim().parse::<i32>().unwrap();

        let m = first_multiple_input[1].trim().parse::<i32>().unwrap();

        let mut ops: Vec<String> = Vec::with_capacity(m as usize);

        for _ in 0..m {
            let ops_item = stdin_iterator.next().unwrap().unwrap();
            ops.push(ops_item);
        }

        let res = cubeSum(matSize, &ops);

        for i in 0..res.len() {
            write!(&mut fptr, "{}", res[i]).ok();

            if i != res.len() - 1 {
                writeln!(&mut fptr).ok();
            }
        }

        writeln!(&mut fptr).ok();
    }
}
