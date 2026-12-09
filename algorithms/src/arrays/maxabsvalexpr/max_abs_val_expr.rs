use std::cmp::{max, min};

pub fn max_abs_val_expr(arr1: Vec<i32>, arr2: Vec<i32>) -> i32 {
    // Direction coefficients for the 4 cases of removing absolute values
    // Each pair (dirs[k], dirs[k+1]) represents coefficients for arr1 and arr2
    let direction_coefficients = vec![1, -1, -1, 1, 1];

    let infinity = 1 << 30; // Large value for initialization (2^30)
    let mut max_result = -infinity;

    for case_idx in 0..4 {
        // Get coefficients for current case
        let coefficient_a = direction_coefficients[case_idx];
        let coefficient_b = direction_coefficients[case_idx + 1];

        // Track maximum and minimum values for current case
        let mut max_value = -infinity;
        let mut min_value = infinity;

        // Process each element in the array
        for i in 0..arr1.len() {
            let value1 = arr1[i];
            let value2 = arr2[i];

            // Calculate the expression based on current coefficients
            let current_combination = coefficient_a * value1 + coefficient_b * value2 + i as i32;

            // Update maximum and minimum values seen so far
            max_value = max(max_value, current_combination);
            min_value = min(min_value, current_combination);

            // Update the overall maximum result
            // The difference (max - min) gives us the maximum absolute expression value
            max_result = max(max_result, max_value - min_value);
        }
    }

    max_result
}

#[cfg(test)]
mod max_abs_value_expression_tests {
    use parameterized::{ide, parameterized};

    ide!();

    use super::*;

    #[parameterized(
        arr1 = {
            vec![1,2,3,4],
            vec![1, -2, -5, 0, 10],
            vec![1, 4, -2, 3],
            vec![1000000, -1000000],
            vec![7, 7, 7, 7, 7, 7],
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
        },
        arr2 = {
            vec![-1, 4, 5, 6],
            vec![0, -2, -1, -7, -4],
            vec![2, -1, 3, -4],
            vec![-1000000, 1000000],
            vec![0, 0, 0, 0, 0, 0],
            vec![8, 7, 6, 5, 4, 3, 2, 1, 0],
        },
        expected = { 13, 20, 13, 4000001, 5, 24 },
    )]
    fn test_max_abs_val_expr(arr1: Vec<i32>, arr2: Vec<i32>, expected: i32) {
        let result = max_abs_val_expr(arr1, arr2);
        assert_eq!(result, expected);
    }
}
