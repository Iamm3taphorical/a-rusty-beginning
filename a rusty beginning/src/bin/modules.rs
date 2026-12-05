// A module groups related items and controls which names are visible outside it.
mod greetings {
    // This function is public inside its parent module.
    pub fn hello(name: &str) -> String {
        format!("Hello, {name}!")
    }

    // Without `pub`, this helper stays private to the greetings module.
    fn language() -> &'static str {
        "Rust"
    }

    pub fn welcome(name: &str) -> String {
        format!("{} Welcome to {}.", hello(name), language())
    }
}

// `use` brings a path into scope so it can be written with a shorter name.
use greetings::hello;

fn main() {
    println!("{}", hello("Lee"));
    println!("{}", greetings::welcome("Lee"));
}
