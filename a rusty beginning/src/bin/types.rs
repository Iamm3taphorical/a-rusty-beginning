fn main() {
    // Rust can often infer a type from the value. An annotation makes it explicit.
    let age: u8 = 12; // unsigned integer: 0 through 255
    let temperature: i32 = -4; // signed integer
    let distance: f64 = 12.5; // decimal number (f64 is the usual default)
    let is_learning: bool = true;
    let first_initial: char = 'R'; // char uses single quotes and stores one Unicode character

    // String literals (&str) are borrowed text. String owns growable text.
    let greeting: &str = "Hello";
    let mut name: String = String::from("Rust");
    name.push('!');

    // Arrays have a fixed size, and every element has the same type.
    let scores: [i32; 3] = [10, 20, 30];
    // A tuple groups values which may have different types.
    let person: (&str, u8) = ("Ari", 8);

    println!("age={age}, temperature={temperature}, distance={distance}");
    println!("learning={is_learning}, initial={first_initial}");
    println!("{greeting}, {name}");
    println!(
        "first score={}, person={} aged {}",
        scores[0], person.0, person.1
    );
}
