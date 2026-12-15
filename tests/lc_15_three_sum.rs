use std::cmp::Ordering;

struct Solution;

impl Solution {
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let mut res = Vec::new();

        for i in 0..nums.len().saturating_sub(2) {
            if nums[i] > 0 {
                break;
            }
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }

            let target = -nums[i];
            let mut l = i + 1;
            let mut r = nums.len().saturating_sub(1);
            while l < r {
                let sum = nums[l] + nums[r];
                match sum.cmp(&target) {
                    Ordering::Greater => r -= 1,
                    Ordering::Less => l += 1,
                    Ordering::Equal => {
                        res.push(vec![nums[i], nums[l], nums[r]]);
                        r -= 1;
                        l += 1;
                        while l < r && nums[l] == nums[l - 1] {
                            l += 1;
                        }
                        while l < r && nums[r] == nums[r + 1] {
                            r -= 1;
                        }
                    }
                }
            }
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn normalized(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut result = Solution::three_sum(nums);
        for triplet in &mut result {
            triplet.sort_unstable();
        }
        result.sort_unstable();
        result
    }

    #[test]
    fn finds_unique_triplets_in_unsorted_input() {
        assert_eq!(
            normalized(vec![-1, 0, 1, 2, -1, -4]),
            vec![vec![-1, -1, 2], vec![-1, 0, 1]]
        );
    }

    #[test]
    fn finds_multiple_pairs_for_the_same_first_value() {
        assert_eq!(
            normalized(vec![-2, 0, 0, 1, 1, 2, 2]),
            vec![vec![-2, 0, 2], vec![-2, 1, 1]]
        );
    }

    #[test]
    fn returns_only_one_triplet_for_repeated_zeros() {
        assert_eq!(Solution::three_sum(vec![0; 5]), vec![vec![0, 0, 0]]);
    }

    #[test]
    fn returns_empty_when_no_triplet_exists() {
        assert!(Solution::three_sum(vec![0, 1, 1]).is_empty());
        assert!(Solution::three_sum(vec![0, 0]).is_empty());
        assert!(Solution::three_sum(vec![]).is_empty());
    }
}
