struct Solution;

impl Solution {
    /// Expects ASCII input and a nonempty target.
    pub fn min_window(s: String, t: String) -> String {
        let mut counter = [0; 128];
        t.bytes().for_each(|c| counter[c as usize] += 1);
        let mut l = 0;
        let mut r = 0;
        let mut min_win = usize::MAX;
        let mut min_l = 0;
        let mut min_r = 0;
        let s_bytes = s.as_bytes();
        let s_len = s_bytes.len();

        while r < s_len {
            counter[s_bytes[r] as usize] -= 1;
            // A positive count means the window still needs that character.
            while counter.iter().all(|&x| x <= 0) {
                let curr_len = r - l + 1;
                if curr_len < min_win {
                    min_win = curr_len;
                    min_l = l;
                    min_r = r;
                }
                counter[s_bytes[l] as usize] += 1;
                l += 1;
            }
            r += 1;
        }

        if min_win == usize::MAX {
            String::new()
        } else {
            s[min_l..=min_r].to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn matches_leetcode_examples() {
        assert_eq!(
            Solution::min_window("ADOBECODEBANC".into(), "ABC".into()),
            "BANC"
        );
        assert_eq!(Solution::min_window("a".into(), "a".into()), "a");
        assert_eq!(Solution::min_window("a".into(), "aa".into()), "");
    }

    #[test]
    fn trims_surplus_copies_but_keeps_required_duplicates() {
        assert_eq!(
            Solution::min_window("AAABBC".into(), "AABC".into()),
            "AABBC"
        );
        assert_eq!(Solution::min_window("ABBC".into(), "AABC".into()), "");
    }

    #[test]
    fn distinguishes_uppercase_and_lowercase() {
        assert_eq!(Solution::min_window("aaBA".into(), "aA".into()), "aBA");
    }

    #[test]
    fn keeps_an_earlier_window_when_later_matches_are_longer() {
        assert_eq!(Solution::min_window("BAxxxB".into(), "AB".into()), "BA");
    }

    #[test]
    fn returns_the_entire_source_when_both_ends_are_required() {
        assert_eq!(Solution::min_window("axxb".into(), "ba".into()), "axxb");
    }
}
