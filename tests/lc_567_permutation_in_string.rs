struct Solution;

impl Solution {
    pub fn check_inclusion(s1: String, s2: String) -> bool {
        let len = s1.len();
        if len > s2.len() {
            return false;
        }

        let mut count = [0i32; 26];
        for byte in s1.bytes() {
            count[(byte - b'a') as usize] += 1;
        }

        let bytes = s2.as_bytes();
        for i in 0..bytes.len() {
            count[(bytes[i] - b'a') as usize] -= 1;

            if i >= len {
                count[(bytes[i - len] - b'a') as usize] += 1;
            }

            if i + 1 >= len && count.iter().all(|&value| value == 0) {
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert!(Solution::check_inclusion("ab".into(), "eidbaooo".into()));
        assert!(!Solution::check_inclusion("ab".into(), "eidboaoo".into()));
    }

    #[test]
    fn matches_only_complete_windows() {
        assert!(!Solution::check_inclusion("ab".into(), "a".into()));
        assert!(!Solution::check_inclusion("ab".into(), "aa".into()));
        assert!(Solution::check_inclusion("ab".into(), "ba".into()));
    }

    #[test]
    fn handles_letters_absent_from_s1() {
        assert!(!Solution::check_inclusion("ab".into(), "zzzz".into()));
        assert!(Solution::check_inclusion("ab".into(), "zzba".into()));
    }

    #[test]
    fn respects_repeated_letter_counts() {
        assert!(!Solution::check_inclusion("aab".into(), "abb".into()));
        assert!(Solution::check_inclusion("aab".into(), "cbaad".into()));
    }
}
