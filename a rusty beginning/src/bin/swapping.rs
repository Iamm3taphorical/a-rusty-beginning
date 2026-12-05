use std::mem;

fn main() {
    let mut left = String::from("tea");
    let mut right = String::from("coffee");
    println!("before: left={left}, right={right}");

    // Method 1: use a temporary variable. The values are moved between bindings.
    let temporary = left;
    left = right;
    right = temporary;
    println!("after temporary swap: left={left}, right={right}");

    // Method 2: swap two mutable places directly. Neither value is lost.
    mem::swap(&mut left, &mut right);
    println!("after mem::swap: left={left}, right={right}");

    // For ordinary Copy values you can use the same techniques:
    let (mut first, mut second) = (1, 2);
    mem::swap(&mut first, &mut second);
    println!("numbers: first={first}, second={second}");
}
