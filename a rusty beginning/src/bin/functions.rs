// `fn` defines a function. Parameters need their types; the arrow declares a return type.
fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn add(left: i32, right: i32) -> i32 {
    left + right // No semicolon: this final expression is returned.
}

fn describe_number(number: i32) -> String {
    // `return` can return early. It is optional for the final expression.
    if number < 0 {
        return String::from("negative");
    }
    String::from("zero or positive")
}

fn main() {
    greet("Sam"); // Calling a function runs its body.

    let sum = add(10, 5);
    println!("10 + 5 = {sum}");
    println!("-2 is {}", describe_number(-2));
    println!("4 is {}", describe_number(4));
}
