struct Solution;

impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        let mut l = 0;
        let mut r = height.len().saturating_sub(1);
        let mut max = 0;

        while l < r {
            let area = (r - l) as i32 * height[l].min(height[r]);
            max = max.max(area);

            if height[l] < height[r] {
                l += 1;
            } else {
                r -= 1;
            }
        }

        max
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
        assert_eq!(Solution::max_area(vec![1, 1]), 1);
    }

    #[test]
    fn finds_best_pair_inside_equal_endpoints() {
        assert_eq!(Solution::max_area(vec![1, 8, 0, 6, 1]), 12);
    }

    #[test]
    fn prefers_width_over_taller_adjacent_lines() {
        assert_eq!(Solution::max_area(vec![5, 8, 8, 5]), 15);
    }

    #[test]
    fn returns_zero_without_two_positive_heights() {
        assert_eq!(Solution::max_area(vec![0, 5, 0]), 0);
        assert_eq!(Solution::max_area(vec![5]), 0);
        assert_eq!(Solution::max_area(vec![]), 0);
    }
}
