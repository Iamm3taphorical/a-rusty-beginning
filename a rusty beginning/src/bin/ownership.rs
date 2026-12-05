fn show_length(text: &String) {
    // `&String` borrows the value. This function can read it but does not own it.
    println!("'{}' has {} bytes", text, text.len());
}

fn take_ownership(text: String) {
    // This function now owns text. It is dropped when the function ends.
    println!("function owns: {text}");
}

fn main() {
    // Each value has one owner. When its owner leaves scope, Rust frees the value.
    let original = String::from("hello");
    show_length(&original); // Borrowing does not move ownership.
    println!("still usable after borrowing: {original}");

    // Assigning a String to another binding moves its ownership.
    let moved = original;
    println!("new owner: {moved}");
    // `original` cannot be used here: its ownership moved to `moved`.

    // `clone` explicitly makes a separate owned copy of heap data.
    let independent_copy = moved.clone();
    take_ownership(moved);
    println!("clone remains usable: {independent_copy}");

    // Integers such as i32 implement Copy, so assigning one copies its value.
    let count = 3_i32;
    let another_count = count;
    println!("Copy values: {count} and {another_count}");
}
