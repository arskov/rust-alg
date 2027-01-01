struct Solution;

impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut stack = Vec::with_capacity(temperatures.len());
        let mut res = vec![0; temperatures.len()];

        for (i, &v) in temperatures.iter().enumerate() {
            while let Some(j) = stack.pop_if(|&mut j| temperatures[j] < v) {
                res[j] = (i - j) as i32;
            }

            stack.push(i);
        }

        res
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(
            Solution::daily_temperatures(vec![73, 74, 75, 71, 69, 72, 76, 73]),
            vec![1, 1, 4, 2, 1, 1, 0, 0]
        );
        assert_eq!(
            Solution::daily_temperatures(vec![30, 40, 50, 60]),
            vec![1, 1, 1, 0]
        );
        assert_eq!(
            Solution::daily_temperatures(vec![30, 60, 90]),
            vec![1, 1, 0]
        );
    }

    #[test]
    fn waits_for_a_strictly_warmer_day() {
        assert_eq!(
            Solution::daily_temperatures(vec![70, 70, 65, 70, 71]),
            vec![4, 3, 1, 1, 0]
        );
    }

    #[test]
    fn returns_zeros_when_temperatures_drop() {
        assert_eq!(
            Solution::daily_temperatures(vec![90, 80, 70]),
            vec![0, 0, 0]
        );
    }

    #[test]
    fn handles_a_single_day() {
        assert_eq!(Solution::daily_temperatures(vec![70]), vec![0]);
    }
}
