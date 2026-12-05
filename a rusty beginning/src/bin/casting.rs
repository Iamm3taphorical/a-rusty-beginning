use std::convert::TryFrom;

fn main() {
    // `as` is concise for numeric casts. Narrowing may discard high bits:
    // 300 does not fit in u8, so this cast wraps/truncates rather than reporting an error.
    let wide: u16 = 300;
    let narrow: u8 = wide as u8;
    println!("wide={wide}; wide as u8={narrow}");

    // A float-to-integer `as` cast also has defined truncating/saturating behavior.
    let price: f64 = 19.99;
    let whole_dollars = price as u32;
    println!("{price} as u32 is {whole_dollars}");

    // Use TryFrom when a conversion could fail and you need to handle that safely.
    match u8::try_from(wide) {
        Ok(value) => println!("{wide} fits in u8 as {value}"),
        Err(error) => println!("{wide} cannot fit in u8: {error}"),
    }

    // Parsing text is not a cast: it can fail, so its result is a Result.
    let input = "42";
    match input.parse::<i32>() {
        Ok(number) => println!("parsed number: {number}"),
        Err(error) => println!("could not parse: {error}"),
    }
}
