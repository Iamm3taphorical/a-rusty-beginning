const DAYS_IN_A_WEEK: u8 = 7; // A constant needs a type and a value known at compile time.

fn main() {
    // `let` creates a binding. Bindings cannot be reassigned unless declared `mut`.
    let lesson_number = 2;
    let mut completed_lessons = 0;
    completed_lessons += 1;

    // Rust convention: snake_case for variables and functions.
    let rust_variable_name = "snake_case";

    // `let` can also introduce a new binding with the same name (shadowing).
    // This is different from changing a value through `mut`.
    let answer = "forty-two";
    let answer = answer.len(); // The new `answer` is a usize, not a string.

    println!("lesson {lesson_number}; completed={completed_lessons}");
    println!("variable naming example: {rust_variable_name}");
    println!("shadowed answer has length {answer}");
    println!("there are {DAYS_IN_A_WEEK} days in a week");

    // Naming conventions: constants use SCREAMING_SNAKE_CASE; types use UpperCamelCase.
}
