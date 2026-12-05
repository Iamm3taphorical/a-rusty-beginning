use a_rusty_beginning::{add_numbers, is_even};

fn main() {
    let total = add_numbers(2, 3);
    assert_eq!(total, 5, "adding 2 and 3 should produce 5");
    assert!(is_even(total + 1), "6 should be even");

    println!("The example checks passed. Run `cargo test` to run unit tests.");
}
