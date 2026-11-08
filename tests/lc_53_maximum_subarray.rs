struct Solution;

impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let mut curr_sum = 0;
        let mut max_sum = i32::MIN;

        for v in nums {
            curr_sum += v;
            max_sum = max_sum.max(curr_sum);
            curr_sum = curr_sum.max(0);
        }

        max_sum
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn maximum_subarray_in_middle() {
        assert_eq!(Solution::max_sub_array(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
    }

    #[test]
    fn single_element() {
        for value in [1, 0, -5] {
            assert_eq!(Solution::max_sub_array(vec![value]), value);
        }
    }

    #[test]
    fn maximum_subarray_is_entire_array() {
        assert_eq!(Solution::max_sub_array(vec![5, 4, -1, 7, 8]), 23);
    }

    #[test]
    fn all_negative() {
        assert_eq!(Solution::max_sub_array(vec![-3, -1, -2]), -1);
    }

    #[test]
    fn zeros_and_negatives() {
        assert_eq!(Solution::max_sub_array(vec![-2, 0, -1, 0]), 0);
        assert_eq!(Solution::max_sub_array(vec![0, 0, 0]), 0);
    }

    #[test]
    fn maximum_subarray_at_either_end() {
        assert_eq!(Solution::max_sub_array(vec![4, 2, -10, 1]), 6);
        assert_eq!(Solution::max_sub_array(vec![1, -10, 4, 2]), 6);
    }
}
