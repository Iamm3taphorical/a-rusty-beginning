fn main() {
    // Vec<T> is a growable list of values, all having the same type T.
    let mut scores: Vec<i32> = vec![10, 20, 30];
    scores.push(40);
    println!("scores={scores:?}; count={}", scores.len());

    // Indexing is concise, but an invalid index panics. `get` is safe and returns
    // Option<&T>: Some(value) when present, or None when the index is missing.
    match scores.get(1) {
        Some(score) => println!("second score is {score}"),
        None => println!("there is no second score"),
    }

    // Borrowing the vector lets us read each item without taking it apart.
    for score in &scores {
        println!("score: {score}");
    }

    // Strings are growable UTF-8 text. `push_str` adds a string slice.
    let mut sentence = String::from("Rust");
    sentence.push_str(" is fun");
    println!("{sentence}");

    // String::len counts UTF-8 bytes, not necessarily visible characters.
    let greeting = String::from("Hi!");
    println!("ASCII greeting: {} bytes", greeting.len());
    let accented = String::from("café");
    println!(
        "'{accented}' is {} bytes and {} Unicode scalar values",
        accented.len(),
        accented.chars().count()
    );
}
