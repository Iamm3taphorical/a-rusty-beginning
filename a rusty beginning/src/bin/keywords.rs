fn main() {
    let mut points = 0; // let creates a binding; mut permits changing it.
    points += 1;

    const BONUS: i32 = 2; // const declares a compile-time constant.
    let total = points + BONUS;

    let message = if total > 0 {
        "positive"
    } else {
        "not positive"
    };
    println!("{message}: {total}");

    for item in 1..=2 {
        // for iterates; in connects the loop to its iterator.
        println!("item={item}");
    }

    match total {
        // match compares a value against patterns.
        0 => println!("zero"),
        1..=3 => println!("from one to three"),
        _ => println!("something else"), // `_` is the catch-all pattern.
    }
}

// Rust keywords have special meaning in the language and usually cannot be
// used as ordinary variable or function names. Frequently used keywords:
//
// Declarations and visibility:
// fn          declares a function
// let         creates a variable binding
// mut         permits changing a binding or a mutable reference's target
// const       declares a compile-time constant
// static      declares a value with a fixed program-wide storage location
// struct      declares a named data type with fields
// enum        declares a type with one of several named variants
// trait       describes behavior a type can implement
// impl        defines methods or implements a trait for a type
// type        creates a type alias
// mod         declares a module
// pub         makes an item visible outside its current privacy boundary
// use         brings a path into scope; `as` can rename that import
// crate       refers to the current crate; `super` refers to its parent module
//
// Decisions and repetition:
// if/else     chooses a branch based on a bool
// match       chooses a branch by matching patterns; arms must be exhaustive
// loop        repeats until it reaches `break`
// while       repeats as long as a boolean condition is true
// for/in      iterates over an iterator, such as a range or collection
// break       exits a loop; `continue` skips to its next iteration
// return      returns from a function
//
// Ownership, types, and methods:
// move        explicitly moves captured values into a closure
// ref         creates a reference in a pattern (most borrowing uses `&`)
// Self        names the implementing type; self is a method's receiver
// where       adds constraints to generic type parameters
// dyn         marks a trait object type, such as `&dyn Describe`
// as          performs a cast or renames an imported item
//
// `String`, `Vec`, `Option`, `Result`, and `Book` are types, not keywords.
// `println!`, `format!`, and `dbg!` are macros: the trailing `!` marks a macro.
// `&`, `&mut`, `->`, `::`, and `..` are operators or punctuation, not keywords.
// Rust also reserves some words for possible future use. Learn additional
// keywords as they appear rather than trying to memorize the entire list.
