struct Solution;

impl Solution {
    pub fn character_replacement(s: String, k: i32) -> i32 {
        let bytes = s.as_bytes();
        let mut counts = [0usize; 26];
        let mut left = 0;
        let mut max_count = 0;
        let k = k as usize;

        for right in 0..bytes.len() {
            let index = (bytes[right] - b'A') as usize;
            counts[index] += 1;
            max_count = max_count.max(counts[index]);

            // A stale max_count can retain an old best length, but cannot grow it.
            if right - left + 1 > max_count + k {
                counts[(bytes[left] - b'A') as usize] -= 1;
                left += 1;
            }
        }

        (bytes.len() - left) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(Solution::character_replacement("ABAB".into(), 2), 4);
        assert_eq!(Solution::character_replacement("AABABBA".into(), 1), 4);
    }

    #[test]
    fn keeps_an_earlier_best_when_max_count_becomes_stale() {
        assert_eq!(Solution::character_replacement("AAABB".into(), 1), 4);
    }

    #[test]
    fn handles_zero_replacements() {
        assert_eq!(Solution::character_replacement("ABAA".into(), 0), 2);
    }

    #[test]
    fn handles_enough_replacements_for_the_entire_string() {
        assert_eq!(Solution::character_replacement("ABCDE".into(), 4), 5);
    }
}
