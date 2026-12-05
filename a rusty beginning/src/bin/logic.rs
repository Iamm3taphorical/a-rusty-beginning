fn is_adult(age: u8) -> bool {
    age >= 18
}

fn can_enter(age: u8, has_ticket: bool) -> bool {
    // `&&` means AND: both conditions must be true.
    is_adult(age) && has_ticket
}

fn main() {
    let age = 20;
    let has_ticket = true;

    let equal = age == 20;
    let not_equal = age != 17;
    let old_enough = age >= 18;
    let within_range = age > 0 && age < 100;
    let special_case = age < 13 || age >= 65; // `||` means OR.
    let not_a_child = !special_case; // `!` flips a boolean.

    println!("equal={equal}, not_equal={not_equal}, old_enough={old_enough}");
    println!("within_range={within_range}, special_case={special_case}");
    println!("not_a_child={not_a_child}");
    println!("can enter: {}", can_enter(age, has_ticket));
}
