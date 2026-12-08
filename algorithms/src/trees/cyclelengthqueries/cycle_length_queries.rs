use std::ops::Shr;

pub fn cycle_length_queries(n: i32, queries: Vec<Vec<i32>>) -> Vec<i32> {
    let mut result = vec![];

    // Process each query to find cycle length
    for query in queries {
        let mut node_a = query[0];
        let mut node_b = query[1];
        // Initialize cycle length counter
        // Starting at 1 accounts for the edge connecting the LCA back to form a cycle
        let mut cycle_length = 1;

        // Find the Lowest Common Ancestor (LCA) by moving up the tree
        // In a binary tree numbered from 1, parent of node x is Math.floor(x / 2)
        while node_a != node_b {
            // Move the larger numbered node up to its parent
            // This ensures both nodes eventually meet at their LCA
            if node_a > node_b {
                node_a = node_a.shr(1);
            } else {
                node_b = node_b.shr(1);
            }
            cycle_length += 1;
        }
        result.push(cycle_length);
    }

    result
}

#[cfg(test)]
mod cycle_length_queries_tests {
    use parameterized::{ide, parameterized};

    ide!();

    use super::*;

    #[parameterized(
        n = {
            3, 2, 4, 2, 5, 10, 25
        },
        queries = {
            vec![vec![5, 3], vec![4, 7], vec![2, 3]],
            vec![vec![1, 2]],
            vec![vec![4, 7], vec![8, 11]],
            vec![vec![2, 3]],
            vec![vec![1, 16], vec![2, 17]],
            vec![vec![512, 1023], vec![512, 513]],
            vec![vec![1, 16777216], vec![16777216, 33554431], vec![16777216, 16777217]],
        },
        expected = {
            vec![4, 5, 3],
            vec![2],
            vec![5,5],
            vec![3],
            vec![5,4],
            vec![19,3],
            vec![25, 49, 3],
        }
    )]
    fn cycle_length_queries_test(n: i32, queries: Vec<Vec<i32>>, expected: Vec<i32>) {
        let result = cycle_length_queries(n, queries);
        assert_eq!(result, expected);
    }
}
