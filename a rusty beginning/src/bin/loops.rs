fn main() {
    // `loop` repeats forever unless you break out of it.
    let mut attempts = 0;
    loop {
        attempts += 1;
        if attempts == 3 {
            break; // `break` exits this loop.
        }
    }
    println!("loop stopped after {attempts} attempts");

    // `while` repeats as long as its boolean condition remains true.
    let mut countdown = 3;
    while countdown > 0 {
        println!("{countdown}");
        countdown -= 1;
    }
    println!("Go!");

    // `for` is the usual choice for ranges and collections.
    for number in 1..=3 {
        println!("inclusive range number: {number}");
    }
    for number in 0..3 {
        println!("exclusive range number: {number}");
    }

    let colors = ["red", "green", "blue"];
    for color in colors {
        println!("color: {color}");
    }

    // `continue` skips the rest of this iteration and starts the next one.
    for number in 1..=5 {
        if number == 3 {
            continue;
        }
        println!("not skipped: {number}");
    }
}
