# Rust Algorithm Practice

Each LeetCode problem lives in a separate file in `tests/`. Cargo discovers these files automatically; no `main()` or module registration is needed. `src/lib.rs` is intentionally empty apart from a comment.

## Running solutions

```sh
cargo test
cargo test --test lc_37_sudoku_solver
cargo test --test lc_1268_word_suggestion_system shared_prefixes_are_sorted_and_limited_to_three
cargo test --test lc_37_sudoku_solver -- --nocapture
```

## Adding a problem

Create `tests/lc_<number>_<name>.rs`:

```rust
struct Solution;

// Paste the LeetCode submission here, including imports and helper types.
impl Solution {
    pub fn example(value: i32) -> i32 {
        value
    }
}

#[test]
fn example_case() {
    assert_eq!(Solution::example(42), 42);
}
```

Each file has its own namespace, so `Solution` and helper names can be reused. When submitting to LeetCode, copy the implementation and any required constants, imports, and helpers; leave out the local `struct Solution;`, tests, and types LeetCode already provides (such as `ListNode`).

## Problems

- [1: two sum](tests/lc_1_two_sum.rs)
- [3: longest substring without repeating characters](tests/lc_3_longest_substring_without_repeating_characters.rs)
- [11: container with most water](tests/lc_11_container_with_most_water.rs)
- [15: 3sum](tests/lc_15_three_sum.rs)
- [20: valid parentheses](tests/lc_20_valid_parentheses.rs)
- [23: merge k sorted lists](tests/lc_23_merge_k_sorted_lists.rs)
- [36: valid sudoku](tests/lc_36_valid_sudoku.rs)
- [37: sudoku solver](tests/lc_37_sudoku_solver.rs)
- [49: group anagrams](tests/lc_49_group_anagrams.rs)
- [53: maximum subarray](tests/lc_53_maximum_subarray.rs)
- [76: minimum window substring](tests/lc_76_minimum_window_substring.rs)
- [121: best time to buy and sell stock](tests/lc_121_best_time_to_buy_and_sell_stock.rs)
- [125: valid palindrome](tests/lc_125_valid_palindrome.rs)
- [128: longest consecutive sequence](tests/lc_128_longest_consecutive_sequence.rs)
- [150: evaluate reverse polish notation](tests/lc_150_evaluate_reverse_polish_notation.rs)
- [151: reverse words string](tests/lc_151_reverse_words_string.rs)
- [155: min stack](tests/lc_155_min_stack.rs)
- [167: two sum II - input array is sorted](tests/lc_167_two_sum_ii.rs)
- [209: minimum size subarray sum](tests/lc_209_minimum_size_subarray_sum.rs)
- [217: contains duplicate](tests/lc_217_contains_duplicate.rs)
- [242: valid anagram](tests/lc_242_valid_anagram.rs)
- [238: product array exept self](tests/lc_238_product_array_exept_self.rs)
- [334: increased triple sequence](tests/lc_334_increased_triple_sequence.rs)
- [345: reverse vowels string](tests/lc_345_reverse_vowels_string.rs)
- [347: top k frequent elements](tests/lc_347_top_k_frequent_elements.rs)
- [424: longest repeating character replacement](tests/lc_424_longest_repeating_character_replacement.rs)
- [496: next greater element I](tests/lc_496_next_greater_element_i.rs)
- [503: next greater element II](tests/lc_503_next_greater_element_ii.rs)
- [567: permutation in string](tests/lc_567_permutation_in_string.rs)
- [605: can place flowers](tests/lc_605_can_place_flowers.rs)
- [713: subarray product less than k](tests/lc_713_subarray_product_less_than_k.rs)
- [739: daily temperatures](tests/lc_739_daily_temperatures.rs)
- [1071: common divisor strings](tests/lc_1071_common_divisor_strings.rs)
- [1268: word suggestion system](tests/lc_1268_word_suggestion_system.rs)
- [1431: kids with candies](tests/lc_1431_kids_with_candies.rs)
- [1768: merge strings alternately](tests/lc_1768_merge_strings_alternately.rs)
