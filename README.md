<div align="center">

# Rust Stack Implementation

A small command-line stack demo written in Rust using `Vec<i32>` as the backing storage.

![Rust](https://img.shields.io/badge/Rust-2024-000000?style=for-the-badge&logo=rust&logoColor=white)
![CLI](https://img.shields.io/badge/App-CLI-2563EB?style=for-the-badge)

</div>

---

## Overview

This repository is a beginner-friendly Rust project that demonstrates the core behavior of a stack:

- Push values onto the stack
- Pop values from the stack
- Peek at the current stack contents
- Exit the interactive loop

The implementation uses Rust's standard `Vec<i32>` type as the stack container.

## How It Works

The program starts with an empty vector:

```rust
let mut vectored_stack: Vec<i32> = Vec::new();
```

It then runs an interactive menu where the user chooses an operation:

| Option | Action |
| --- | --- |
| `1` | Show the current stack |
| `2` | Push a number |
| `3` | Pop the top number |
| `4` | Exit |

## Repository Structure

```text
.
|-- Cargo.toml
|-- Cargo.lock
`-- src/
    `-- main.rs
```

## Requirements

- Rust toolchain
- Cargo

Install Rust with `rustup` if it is not already available:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Run

Start the program:

```bash
cargo run
```

Example interaction:

```text
Choose Operation:
1. Peek
2. Push
3. Pop
4. Exit
2
Enter the value to insert:
10
Pushed Value: 10
1
Current Vector: [10]
3
Popped Some(10)
4
```

## Concepts Practiced

- Mutable vectors
- Borrowing mutable and immutable references
- Reading from standard input
- Parsing strings into numbers
- Pattern matching with `match`
- Separating behavior into small functions

## Current Limitations

- Input parsing uses `expect`, so invalid input exits the program.
- The menu is printed once at startup rather than after every operation.
- The stack only stores `i32` values.
- There are no automated tests yet.

## Possible Improvements

- Reprint the menu after each operation
- Handle invalid input without panicking
- Add a `clear` operation
- Add tests for push, pop, and peek behavior
- Move stack logic into a reusable `Stack` struct

## License

No license file is currently included. Add one before reusing or distributing this project.
