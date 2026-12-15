struct Solution;

impl Solution {
    /// Expects ASCII input.
    pub fn length_of_longest_substring(s: String) -> i32 {
        // Store the index after each character's last occurrence, or zero if unseen.
        let mut last_seen = [0usize; 128];
        let mut left = 0;
        let mut max_len = 0;

        for (right, ch) in s.bytes().enumerate() {
            let idx = ch as usize;
            left = left.max(last_seen[idx]);
            max_len = max_len.max(right - left + 1);
            last_seen[idx] = right + 1;
        }

        max_len as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(Solution::length_of_longest_substring("abcabcbb".into()), 3);
        assert_eq!(Solution::length_of_longest_substring("bbbbb".into()), 1);
        assert_eq!(Solution::length_of_longest_substring("pwwkew".into()), 3);
    }

    #[test]
    fn handles_empty_and_single_character_strings() {
        assert_eq!(Solution::length_of_longest_substring(String::new()), 0);
        assert_eq!(Solution::length_of_longest_substring("x".into()), 1);
    }

    #[test]
    fn keeps_the_unique_suffix_after_a_repeat() {
        assert_eq!(Solution::length_of_longest_substring("dvdf".into()), 3);
    }

    #[test]
    fn ignores_repeats_outside_the_current_window() {
        assert_eq!(Solution::length_of_longest_substring("abba".into()), 2);
    }

    #[test]
    fn distinguishes_case_digits_spaces_and_symbols() {
        assert_eq!(Solution::length_of_longest_substring("aA1 !".into()), 5);
    }
}
