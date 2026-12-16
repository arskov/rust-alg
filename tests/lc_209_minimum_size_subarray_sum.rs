struct Solution;

impl Solution {
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        let mut l = 0;
        let mut min_len = i32::MAX;
        let mut curr = 0;

        for r in 0..nums.len() {
            curr += nums[r];
            while curr >= target {
                min_len = min_len.min((r - l + 1) as i32);
                curr -= nums[l];
                l += 1;
            }
        }

        if min_len == i32::MAX {
            0
        } else {
            min_len
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(Solution::min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
        assert_eq!(Solution::min_sub_array_len(4, vec![1, 4, 4]), 1);
        assert_eq!(Solution::min_sub_array_len(11, vec![1; 8]), 0);
    }

    #[test]
    fn handles_single_element_windows() {
        assert_eq!(Solution::min_sub_array_len(7, vec![7]), 1);
        assert_eq!(Solution::min_sub_array_len(7, vec![8]), 1);
        assert_eq!(Solution::min_sub_array_len(7, vec![6]), 0);
    }

    #[test]
    fn counts_both_ends_when_the_entire_array_is_required() {
        assert_eq!(Solution::min_sub_array_len(10, vec![2, 3, 5]), 3);
    }

    #[test]
    fn shrinks_multiple_times_at_the_same_right_edge() {
        assert_eq!(Solution::min_sub_array_len(9, vec![1, 1, 1, 5, 5]), 2);
    }
}
