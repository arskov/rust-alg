struct Solution;

impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let bytes = s.as_bytes();
        let mut l = 0;
        let mut r = bytes.len().saturating_sub(1);
        while l < r {
            while l < r && !bytes[l].is_ascii_alphanumeric() {
                l += 1;
            }
            while l < r && !bytes[r].is_ascii_alphanumeric() {
                r -= 1;
            }
            if l >= r {
                break;
            }
            if !bytes[l].eq_ignore_ascii_case(&bytes[r]) {
                return false;
            }
            l += 1;
            r -= 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn ignores_case_spaces_and_punctuation() {
        assert!(Solution::is_palindrome(
            "A man, a plan, a canal: Panama".into()
        ));
        assert!(!Solution::is_palindrome("race a car".into()));
    }

    #[test]
    fn includes_digits_in_comparisons() {
        assert!(Solution::is_palindrome("1a-A1".into()));
        assert!(!Solution::is_palindrome("0P".into()));
    }

    #[test]
    fn accepts_empty_and_non_alphanumeric_input() {
        assert!(Solution::is_palindrome(String::new()));
        assert!(Solution::is_palindrome(" ".into()));
        assert!(Solution::is_palindrome("...!?".into()));
    }

    #[test]
    fn accepts_one_alphanumeric_character() {
        assert!(Solution::is_palindrome("!x?".into()));
    }
}
