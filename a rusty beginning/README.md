# A Rusty Beginning

A collection of small, runnable Rust lessons for learning the language one idea at a time. Each example is an independent program in `src/bin/`; run it without changing directories from this folder:

```text
cargo run --target x86_64-pc-windows-gnu --bin output_comments
cargo run --target x86_64-pc-windows-gnu --bin types
cargo run --target x86_64-pc-windows-gnu --bin variables
cargo run --target x86_64-pc-windows-gnu --bin functions
cargo run --target x86_64-pc-windows-gnu --bin conditions
cargo run --target x86_64-pc-windows-gnu --bin logic
cargo run --target x86_64-pc-windows-gnu --bin loops
cargo run --target x86_64-pc-windows-gnu --bin swapping
cargo run --target x86_64-pc-windows-gnu --bin casting
cargo run --target x86_64-pc-windows-gnu --bin collections
cargo run --target x86_64-pc-windows-gnu --bin ownership
cargo run --target x86_64-pc-windows-gnu --bin references
cargo run --target x86_64-pc-windows-gnu --bin enums_match
cargo run --target x86_64-pc-windows-gnu --bin option_result
cargo run --target x86_64-pc-windows-gnu --bin structs_traits
cargo run --target x86_64-pc-windows-gnu --bin modules
cargo run --target x86_64-pc-windows-gnu --bin testing
cargo run --target x86_64-pc-windows-gnu --bin keywords
cargo test --target x86_64-pc-windows-gnu
```

For the recommended learning order, explanations, and study routine, open `LEARNING_ORDER.txt` first. These commands use the Windows GNU target. Install it and a compatible linker with:

```text
rustup target add x86_64-pc-windows-gnu
scoop install mingw-winlibs
```

Open a new terminal after installation so Windows picks up the MinGW `PATH` update. If you already have the Visual C++ build tools and linker installed, you can omit `--target x86_64-pc-windows-gnu`. You can check every lesson with `cargo check --all-targets`. There are no external Rust dependencies. The existing introductory PDF in this folder is left untouched.

## Lessons

| File / command | What it teaches |
| --- | --- |
| `output_comments.rs` / `output_comments` | Printing, formatting, debug output, and comment styles |
| `types.rs` / `types` | Integers, decimals, booleans, characters, strings, arrays, tuples, and type annotations |
| `variables.rs` / `variables` | `let`, `mut`, naming conventions, constants, and shadowing |
| `functions.rs` / `functions` | Defining and calling functions, parameters, return values, and expression returns |
| `conditions.rs` / `conditions` | `if`, `else if`, `else`, and `if` as an expression |
| `logic.rs` / `logic` | Boolean values, comparison, logical operators, and functions returning `bool` |
| `loops.rs` / `loops` | `loop`, `while`, `for`, ranges, and iterating through a collection |
| `swapping.rs` / `swapping` | Swapping values with a temporary and with `std::mem::swap` |
| `casting.rs` / `casting` | `as` for simple numeric conversions and checked conversions with `TryFrom` |
| `collections.rs` / `collections` | `Vec`, `String`, safe indexing, iteration, and UTF-8 basics |
| `ownership.rs` / `ownership` | Ownership, moves, clones, borrowing, scopes, and `Copy` |
| `references.rs` / `references` | Passing shared and mutable references into functions |
| `enums_match.rs` / `enums_match` | Enums, exhaustive `match`, and `if let` |
| `option_result.rs` / `option_result` | Optional values, fallible operations, `Result`, and `?` |
| `structs_traits.rs` / `structs_traits` | Structs, methods, associated functions, traits, and composition as Rust's common OOP tools |
| `modules.rs` / `modules` | Modules, visibility, private items, and `use` |
| `src/lib.rs`, `testing.rs` / `testing` | Reusable library functions, assertions, and unit tests |
| `keywords.rs` / `keywords` | Main keyword groups, their roles, and the difference between keywords, types, and macros |

## A good way to learn

1. Read one file from top to bottom, including its comments.
2. Run it and compare the output with what you expected.
3. Change a value or add a print statement, then run it again.
4. If you want to test a deliberately invalid example, make the change temporarily and run `cargo check --bin <name>`. Rust's compiler messages are part of the learning process; restore the working example afterward.
5. Run `cargo test --target x86_64-pc-windows-gnu` to execute the small unit tests in `src/lib.rs`.

Rust doesn't use classes in the same way as Java or C++. The `structs_traits` lesson shows how data (`struct`), behavior (`impl`), shared interfaces (`trait`), and composition fit together in idiomatic Rust.

The `keywords` lesson focuses on the keywords that appear in this beginner collection, not every reserved word in the Rust language.
