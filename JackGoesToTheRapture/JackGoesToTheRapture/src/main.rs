
use std::io::{self, BufRead};

fn getCost(
    g_nodes: i32,
    g_from: &[i32],
    g_to: &[i32],
    g_weight: &[i32],
) {
    let n = g_nodes as usize;

    // Store edges as (weight, starting station, ending station)
    let mut edges: Vec<(i32, usize, usize)> = Vec::new();

    for i in 0..g_from.len() {
        let u = (g_from[i] - 1) as usize;
        let v = (g_to[i] - 1) as usize;
        let w = g_weight[i];

        edges.push((w, u, v));
    }

    // Sort edges by weight
    edges.sort();

    // Initially, every station is its own parent
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size: Vec<usize> = vec![1; n];

    // Process edges from smallest weight to largest
    for (weight, u, v) in edges {

        // Find root of u
        let mut root_u = u;
        while parent[root_u] != root_u {
            root_u = parent[root_u];
        }

        // Find root of v
        let mut root_v = v;
        while parent[root_v] != root_v {
            root_v = parent[root_v];
        }

        // Connect the two groups if they are different
        if root_u != root_v {

            if size[root_u] < size[root_v] {
                parent[root_u] = root_v;
                size[root_v] += size[root_u];
            } else {
                parent[root_v] = root_u;
                size[root_u] += size[root_v];
            }
        }

        // Check whether station 1 and destination are connected
        let mut source_root = 0;
        while parent[source_root] != source_root {
            source_root = parent[source_root];
        }

        let mut destination_root = n - 1;
        while parent[destination_root] != destination_root {
            destination_root = parent[destination_root];
        }

        if source_root == destination_root {
            println!("{}", weight);
            return;
        }
    }

    println!("NO PATH EXISTS");
}

fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let g_nodes_edges: Vec<String> = stdin_iterator.next().unwrap().unwrap()
        .split(' ')
        .map(|s| s.to_string())
        .collect();

    let g_nodes = g_nodes_edges[0].trim().parse::<i32>().unwrap();
    let g_edges = g_nodes_edges[1].trim().parse::<i32>().unwrap();

    let mut g_from: Vec<i32> = Vec::with_capacity(g_edges as usize);
    let mut g_to: Vec<i32> = Vec::with_capacity(g_edges as usize);
    let mut g_weight: Vec<i32> = Vec::with_capacity(g_edges as usize);

    for _ in 0..g_edges {
        let g_from_to: Vec<String> = stdin_iterator.next().unwrap().unwrap()
            .split(' ')
            .map(|s| s.to_string())
            .collect();

        let g_from_temp = g_from_to[0].trim().parse::<i32>().unwrap();
        let g_to_temp = g_from_to[1].trim().parse::<i32>().unwrap();
        let g_weight_temp = g_from_to[2].trim().parse::<i32>().unwrap();

        g_from.push(g_from_temp);
        g_to.push(g_to_temp);
        g_weight.push(g_weight_temp);
    }

    getCost(g_nodes, &g_from, &g_to, &g_weight);
}