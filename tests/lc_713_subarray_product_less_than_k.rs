struct Solution;

impl Solution {
    pub fn num_subarray_product_less_than_k(nums: Vec<i32>, k: i32) -> i32 {
        if k <= 1 {
            return 0;
        }

        let mut total_count = 0;
        let mut product = 1;
        let mut l = 0;

        for r in 0..nums.len() {
            product *= nums[r];
            while product >= k {
                product /= nums[l];
                l += 1;
            }

            // Each valid start in l..=r contributes one subarray, or none if l == r + 1.
            total_count += r + 1 - l;
        }

        total_count as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(
            Solution::num_subarray_product_less_than_k(vec![10, 5, 2, 6], 100),
            8
        );
        assert_eq!(
            Solution::num_subarray_product_less_than_k(vec![1, 2, 3], 0),
            0
        );
    }

    #[test]
    fn handles_empty_windows_and_resumes_counting() {
        assert_eq!(Solution::num_subarray_product_less_than_k(vec![5], 5), 0);
        assert_eq!(
            Solution::num_subarray_product_less_than_k(vec![2, 9, 2, 3], 7),
            4
        );
    }

    #[test]
    fn counts_all_subarrays_of_ones_only_when_k_exceeds_one() {
        assert_eq!(Solution::num_subarray_product_less_than_k(vec![1; 3], 1), 0);
        assert_eq!(Solution::num_subarray_product_less_than_k(vec![1; 3], 2), 6);
    }
}
