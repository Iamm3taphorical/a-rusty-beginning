fn main() {
    let temperature = 22;

    // The condition must be a bool; Rust does not treat numbers as true/false.
    if temperature < 0 {
        println!("freezing");
    } else if temperature < 18 {
        println!("cool");
    } else {
        println!("warm");
    }

    // `if` is also an expression: both branches produce a value of the same type.
    let clothing = if temperature < 18 {
        "a jacket"
    } else {
        "a t-shirt"
    };
    println!("You might want {clothing}.");

    let number = -3;
    if number < 0 {
        println!("{number} is negative");
    } else {
        println!("{number} is zero or positive");
    }
}
