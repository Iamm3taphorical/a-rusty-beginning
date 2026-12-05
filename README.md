# A Rusty Beginning

A beginner-friendly set of small Rust programs, with explanations and a guided reading order. Each lesson is an independent executable example.

The Cargo project lives in the [`a rusty beginning/`](a%20rusty%20beginning/) folder alongside the original introductory PDF. Start with the [ordered learning guide](a%20rusty%20beginning/LEARNING_ORDER.txt).

## Run a lesson

On Windows, install the GNU Rust target and MinGW linker if they are not already installed:

```powershell
rustup target add x86_64-pc-windows-gnu
scoop install mingw-winlibs
```

Open a terminal at the repository root, then enter the Cargo project folder:

```powershell
cd "a rusty beginning"
cargo run --target x86_64-pc-windows-gnu --bin output_comments
```

Replace `output_comments` with any lesson name from the table below. Run every unit test with:

```powershell
cargo test --target x86_64-pc-windows-gnu
```

If you already have the Visual C++ build tools and linker installed, omit `--target x86_64-pc-windows-gnu` from the Cargo commands. After installing MinGW, open a new terminal so Windows loads the updated `PATH`.

## Lessons

| Lesson | Topics |
| --- | --- |
| [output_comments.rs](a%20rusty%20beginning/src/bin/output_comments.rs) (`output_comments`) | Printing, formatting, debug output, and comment styles |
| [types.rs](a%20rusty%20beginning/src/bin/types.rs) (`types`) | Integers, decimals, booleans, characters, strings, arrays, tuples, and type annotations |
| [variables.rs](a%20rusty%20beginning/src/bin/variables.rs) (`variables`) | `let`, `mut`, naming conventions, constants, and shadowing |
| [functions.rs](a%20rusty%20beginning/src/bin/functions.rs) (`functions`) | Function definitions and calls, parameters, and return values |
| [conditions.rs](a%20rusty%20beginning/src/bin/conditions.rs) (`conditions`) | `if`, `else if`, `else`, and `if` as an expression |
| [logic.rs](a%20rusty%20beginning/src/bin/logic.rs) (`logic`) | Boolean values, comparisons, logical operators, and bool-returning functions |
| [loops.rs](a%20rusty%20beginning/src/bin/loops.rs) (`loops`) | `loop`, `while`, `for`, ranges, `break`, and `continue` |
| [swapping.rs](a%20rusty%20beginning/src/bin/swapping.rs) (`swapping`) | Swapping values with a temporary and with `std::mem::swap` |
| [casting.rs](a%20rusty%20beginning/src/bin/casting.rs) (`casting`) | Numeric casts, checked conversions, and parsing |
| [collections.rs](a%20rusty%20beginning/src/bin/collections.rs) (`collections`) | `Vec`, `String`, safe lookups, iteration, and UTF-8 basics |
| [ownership.rs](a%20rusty%20beginning/src/bin/ownership.rs) (`ownership`) | Ownership, moves, clones, borrowing, scopes, and `Copy` |
| [references.rs](a%20rusty%20beginning/src/bin/references.rs) (`references`) | Shared and mutable references, including passing references to functions |
| [enums_match.rs](a%20rusty%20beginning/src/bin/enums_match.rs) (`enums_match`) | Enums, exhaustive `match`, and `if let` |
| [option_result.rs](a%20rusty%20beginning/src/bin/option_result.rs) (`option_result`) | Optional values, fallible operations, `Result`, and `?` |
| [structs_traits.rs](a%20rusty%20beginning/src/bin/structs_traits.rs) (`structs_traits`) | Structs, methods, traits, and composition as common Rust OOP tools |
| [modules.rs](a%20rusty%20beginning/src/bin/modules.rs) (`modules`) | Modules, visibility, private items, and `use` |
| [testing.rs](a%20rusty%20beginning/src/bin/testing.rs) (`testing`) | Assertions and calling reusable library functions |
| [keywords.rs](a%20rusty%20beginning/src/bin/keywords.rs) (`keywords`) | Common keyword groups and the difference between keywords, types, and macros |

The reusable functions and unit tests are in [`src/lib.rs`](a%20rusty%20beginning/src/lib.rs). Run `cargo check --all-targets` from inside the Cargo project folder to check all lessons.

## Study suggestions

1. Follow `a rusty beginning/LEARNING_ORDER.txt`; it orders lessons by prerequisite.
2. Read a lesson's comments, predict its output, and run it.
3. Change one value or add a line, then run it again.
4. Use `cargo check --bin <lesson-name>` to see compiler diagnostics for one lesson.
5. Treat compiler messages as feedback, especially when learning ownership and borrowing.

Rust does not use classes in the same way as Java or C++. The OOP lesson demonstrates data with `struct`, methods with `impl`, shared behavior with `trait`, and composition.
