struct Solution;

fn op(opcode: &str, first: i32, second: i32) -> i32 {
    match opcode {
        "+" => first + second,
        "-" => first - second,
        "*" => first * second,
        "/" => first / second,
        _ => unreachable!(),
    }
}

impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack = Vec::new();
        for e in tokens {
            match e.as_str() {
                opcode @ ("+" | "-" | "*" | "/") => {
                    let second = stack.pop().unwrap();
                    let first = stack.pop().unwrap();
                    stack.push(op(opcode, first, second));
                }
                s => stack.push(s.parse().unwrap()),
            }
        }
        stack.pop().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn eval(expression: &str) -> i32 {
        let tokens = expression.split_whitespace().map(String::from).collect();
        Solution::eval_rpn(tokens)
    }

    #[test]
    fn evaluates_leetcode_examples() {
        assert_eq!(eval("2 1 + 3 *"), 9);
        assert_eq!(eval("4 13 5 / +"), 6);
        assert_eq!(eval("10 6 9 3 + -11 * / * 17 + 5 +"), 22);
    }

    #[test]
    fn preserves_operand_order() {
        assert_eq!(eval("7 12 -"), -5);
        assert_eq!(eval("8 4 2 / -"), 6);
    }

    #[test]
    fn truncates_negative_quotients_toward_zero() {
        assert_eq!(eval("-7 3 /"), -2);
        assert_eq!(eval("7 -3 /"), -2);
    }

    #[test]
    fn returns_a_single_negative_number() {
        assert_eq!(eval("-42"), -42);
    }
}
