//! Small reusable functions used by the testing lesson.

/// Adds two signed integers.
pub fn add_numbers(left: i32, right: i32) -> i32 {
    left + right
}

/// Returns `true` when the number has no remainder after division by two.
pub fn is_even(number: i32) -> bool {
    number % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::{add_numbers, is_even};

    #[test]
    fn addition_returns_the_sum() {
        assert_eq!(add_numbers(2, 3), 5);
    }

    #[test]
    fn even_check_handles_even_and_odd_values() {
        assert!(is_even(6));
        assert!(!is_even(7));
    }
}
