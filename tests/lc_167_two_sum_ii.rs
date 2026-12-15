use std::cmp::Ordering;

struct Solution;

impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let mut l = 0;
        let mut r = numbers.len().saturating_sub(1);

        while l < r {
            let sum = numbers[l] + numbers[r];

            match sum.cmp(&target) {
                Ordering::Equal => return vec![l as i32 + 1, r as i32 + 1],
                Ordering::Greater => r -= 1,
                Ordering::Less => l += 1,
            }
        }

        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn returns_one_based_indices() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![2, 3, 4], 6), vec![1, 3]);
        assert_eq!(Solution::two_sum(vec![-1, 0], -1), vec![1, 2]);
    }

    #[test]
    fn moves_both_pointers_to_find_an_interior_pair() {
        assert_eq!(Solution::two_sum(vec![-5, -2, 1, 6, 12], 4), vec![2, 4]);
    }

    #[test]
    fn uses_distinct_indices_for_equal_values() {
        assert_eq!(Solution::two_sum(vec![1, 3, 3, 8], 6), vec![2, 3]);
    }

    #[test]
    fn returns_empty_when_no_pair_exists() {
        assert!(Solution::two_sum(vec![], 0).is_empty());
        assert!(Solution::two_sum(vec![1, 3, 8], 6).is_empty());
    }
}
