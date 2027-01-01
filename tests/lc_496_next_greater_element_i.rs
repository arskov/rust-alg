use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn next_greater_element(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        let mut stack = Vec::with_capacity(nums2.len());
        let mut mapping = HashMap::with_capacity(nums2.len());
        for n in nums2 {
            while let Some(v) = stack.pop_if(|&mut v| n > v) {
                mapping.insert(v, n);
            }
            stack.push(n);
        }
        nums1
            .iter()
            .map(|n| mapping.get(n).copied().unwrap_or(-1))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(
            Solution::next_greater_element(vec![4, 1, 2], vec![1, 3, 4, 2]),
            vec![-1, 3, -1]
        );
        assert_eq!(
            Solution::next_greater_element(vec![2, 4], vec![1, 2, 3, 4]),
            vec![3, -1]
        );
    }

    #[test]
    fn finds_the_same_next_greater_element_for_multiple_values() {
        assert_eq!(
            Solution::next_greater_element(vec![2, 3, 1], vec![3, 2, 1, 4]),
            vec![4, 4, 4]
        );
    }

    #[test]
    fn returns_the_first_greater_value_in_query_order() {
        assert_eq!(
            Solution::next_greater_element(vec![3, 1, 2], vec![2, 1, 3, 5]),
            vec![5, 3, 3]
        );
    }

    #[test]
    fn returns_minus_one_for_decreasing_values() {
        assert_eq!(
            Solution::next_greater_element(vec![3, 2, 1], vec![3, 2, 1]),
            vec![-1, -1, -1]
        );
    }
}
