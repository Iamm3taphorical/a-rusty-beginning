use std::num::ParseIntError;

fn parse_number(text: &str) -> Result<i32, ParseIntError> {
    // Parsing can fail, so Rust returns either Ok(number) or Err(error).
    text.parse()
}

fn double_number(text: &str) -> Result<i32, ParseIntError> {
    // `?` returns the error to the caller immediately; otherwise, it unwraps Ok.
    let number = text.parse::<i32>()?;
    Ok(number * 2)
}

fn main() {
    // Option represents a value that may be absent: Some(value) or None.
    let middle_name: Option<&str> = None;
    match middle_name {
        Some(name) => println!("middle name: {name}"),
        None => println!("no middle name was provided"),
    }

    // Result represents success or failure: Ok(value) or Err(error).
    for input in ["21", "not a number"] {
        match parse_number(input) {
            Ok(number) => println!("{input} parsed as {number}"),
            Err(error) => println!("could not parse '{input}': {error}"),
        }
    }

    match double_number("12") {
        Ok(result) => println!("double is {result}"),
        Err(error) => println!("could not double input: {error}"),
    }

    // Avoid `unwrap()` for data that might be invalid: it panics on Err/None.
    // Prefer `match`, `if let`, or `?` so the absence/failure is handled.
}
