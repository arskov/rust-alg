struct MinStack {
    store: Vec<(i32, i32)>,
}

impl MinStack {
    fn new() -> Self {
        Self { store: Vec::new() }
    }

    fn push(&mut self, value: i32) {
        match self.store.last() {
            Some(&(_, m)) => self.store.push((value, m.min(value))),
            None => self.store.push((value, value)),
        }
    }

    fn pop(&mut self) {
        _ = self.store.pop();
    }

    fn top(&self) -> i32 {
        match self.store.last() {
            Some(&(v, _)) => v,
            None => i32::MAX,
        }
    }

    fn get_min(&self) -> i32 {
        match self.store.last() {
            Some(&(_, m)) => m,
            None => i32::MAX,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MinStack;

    #[test]
    fn restores_previous_minimum_after_pop() {
        let mut stack = MinStack::new();
        stack.push(-2);
        stack.push(0);
        stack.push(-3);
        assert_eq!(stack.get_min(), -3);

        stack.pop();
        assert_eq!(stack.top(), 0);
        assert_eq!(stack.get_min(), -2);
    }

    #[test]
    fn keeps_minimum_until_last_copy_is_popped() {
        let mut stack = MinStack::new();
        stack.push(5);
        stack.push(1);
        stack.push(3);
        stack.push(1);

        stack.pop();
        assert_eq!(stack.top(), 3);
        assert_eq!(stack.get_min(), 1);
        stack.pop();
        assert_eq!(stack.get_min(), 1);
        stack.pop();
        assert_eq!(stack.get_min(), 5);
    }

    #[test]
    fn handles_integer_extremes() {
        let mut stack = MinStack::new();
        stack.push(i32::MAX);
        stack.push(i32::MIN);
        stack.push(i32::MAX);
        assert_eq!(stack.top(), i32::MAX);
        assert_eq!(stack.get_min(), i32::MIN);

        stack.pop();
        assert_eq!(stack.top(), i32::MIN);
        stack.pop();
        assert_eq!(stack.get_min(), i32::MAX);
    }

    #[test]
    fn handles_empty_stack_and_reuse() {
        let mut stack = MinStack::new();
        stack.push(-1);
        stack.pop();
        stack.pop();
        assert_eq!(stack.top(), i32::MAX);
        assert_eq!(stack.get_min(), i32::MAX);

        stack.push(7);
        assert_eq!(stack.top(), 7);
        assert_eq!(stack.get_min(), 7);
    }
}
