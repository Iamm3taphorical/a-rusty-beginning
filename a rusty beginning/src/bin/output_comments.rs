//! Output, formatting, and comments are useful from the very first Rust program.

fn main() {
    // `println!` prints a line; `print!` prints without adding a newline.
    let subject = "Rust";
    print!("Hello, ");
    println!("{subject}!");

    // `format!` builds a String instead of printing it.
    let lesson = 1;
    let message = format!("Lesson {lesson}: learning Rust");
    println!("{message}");

    // Formatting placeholders use Display (`{}`) or Debug (`{:?}`).
    // Debug is handy for inspecting arrays, tuples, and many structs.
    let coordinates = (4, 9);
    println!("Display: x={}, y={}", coordinates.0, coordinates.1);
    println!("Debug: {coordinates:?}");

    // `dbg!` prints a value and its source location to stderr, then returns it.
    let total = dbg!(2 + 3);
    println!("dbg! returned {total}");

    /*
        Block comments can span multiple lines.
        Rust block comments may also be nested.
    */
}

/// Documentation comments (`///`) can become generated API documentation.
/// Run `cargo doc --open` from the project folder to explore Rust documentation.
fn _documented_example() {}
