struct Solution;

impl Solution {
    pub fn next_greater_elements(nums: Vec<i32>) -> Vec<i32> {
        let mut stack = Vec::with_capacity(nums.len());
        let mut result = vec![-1; nums.len()];

        for (i, &v) in nums.iter().enumerate() {
            while let Some(j) = stack.pop_if(|&mut j| nums[j] < v) {
                result[j] = v;
            }
            stack.push(i);
        }

        for &v in &nums {
            while let Some(j) = stack.pop_if(|&mut j| nums[j] < v) {
                result[j] = v;
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(
            Solution::next_greater_elements(vec![1, 2, 1]),
            vec![2, -1, 2]
        );
        assert_eq!(
            Solution::next_greater_elements(vec![1, 2, 3, 4, 3]),
            vec![2, 3, 4, -1, 4]
        );
    }

    #[test]
    fn finds_the_first_greater_value_after_wrapping() {
        assert_eq!(
            Solution::next_greater_elements(vec![3, 5, 4, 2, 1]),
            vec![5, -1, 5, 3, 3]
        );
    }

    #[test]
    fn skips_equal_values_in_both_passes() {
        assert_eq!(
            Solution::next_greater_elements(vec![2, 2, 3, 3, 2]),
            vec![3, 3, -1, -1, 3]
        );
    }

    #[test]
    fn handles_negative_values() {
        assert_eq!(
            Solution::next_greater_elements(vec![-2, -5, -3]),
            vec![-1, -3, -2]
        );
    }

    #[test]
    fn returns_minus_one_for_a_single_element() {
        assert_eq!(Solution::next_greater_elements(vec![7]), vec![-1]);
    }
}
