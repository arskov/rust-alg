struct Solution;

impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut stack = Vec::with_capacity(s.len());
        for c in s.bytes() {
            match c {
                b'(' | b'{' | b'[' => stack.push(c),
                b')' => match stack.last() {
                    Some(b'(') => _ = stack.pop(),
                    None => return false,
                    Some(_) => return false,
                },
                b'}' => match stack.last() {
                    Some(b'{') => _ = stack.pop(),
                    None => return false,
                    Some(_) => return false,
                },
                b']' => match stack.last() {
                    Some(b'[') => _ = stack.pop(),
                    None => return false,
                    Some(_) => return false,
                },
                _ => return false,
            }
        }
        if stack.len() == 0 {
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn accepts_adjacent_and_nested_pairs() {
        assert!(Solution::is_valid("()".into()));
        assert!(Solution::is_valid("()[]{}".into()));
        assert!(Solution::is_valid("({[]})".into()));
    }

    #[test]
    fn rejects_mismatched_and_crossed_pairs() {
        assert!(!Solution::is_valid("(]".into()));
        assert!(!Solution::is_valid("[}".into()));
        assert!(!Solution::is_valid("([)]".into()));
    }

    #[test]
    fn rejects_closing_brackets_without_an_opener() {
        assert!(!Solution::is_valid(")(".into()));
        assert!(!Solution::is_valid("[]}".into()));
        assert!(!Solution::is_valid("]".into()));
    }

    #[test]
    fn rejects_unclosed_brackets() {
        assert!(!Solution::is_valid("(".into()));
        assert!(!Solution::is_valid("{[]".into()));
    }

    #[test]
    fn rejects_non_bracket_characters() {
        assert!(!Solution::is_valid("(a)".into()));
    }
}
