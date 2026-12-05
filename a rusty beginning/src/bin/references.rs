fn print_message(message: &str) {
    // Shared reference: read-only access. `&str` accepts string slices naturally.
    println!("message: {message}");
}

fn add_exclamation(message: &mut String) {
    // Mutable reference: this function is allowed to change the borrowed String.
    message.push('!');
}

fn main() {
    let greeting = String::from("Hello");
    print_message(&greeting); // Pass a reference; greeting keeps ownership.
    println!("still owned here: {greeting}");

    let mut announcement = String::from("Rust is fun");
    add_exclamation(&mut announcement);
    println!("{announcement}");

    // At a time, a value may have either many shared references OR one mutable
    // reference, not both. This prevents conflicting reads and writes.
}
