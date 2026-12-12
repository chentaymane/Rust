# Learning Rust

I use this repository to practice Rust. Each folder focuses on a topic and includes my notes on what I learned while writing the code.

| Topic | What I practiced |
| --- | --- |
| [Variables](variables/README.md) | Types, arithmetic, and control flow |
| [Memory](memory/README.md) | Ownership, borrowing, and mutation |
| [Data](data/README.md) | Collections and data modeling |
| [Patterns](patterns/README.md) | Recognizing cases in text and values |
| [Errors](errors/README.md) | Recoverable errors, missing values, and panics |
| [Crates](crates/README.md) | Modules, dependencies, and macros |
| [Traits](traits/README.md) | Generic types and shared behavior |
| [Lifetimes](lifetimes/README.md) | Borrowed results and generic matrices |
| [Features](features/README.md) | Closures and iterators |
| [Pointers](pointers/README.md) | Heap allocation and shared ownership |

## Working on an exercise

Each exercise has its own `Cargo.toml`. From the repository root, check one exercise by passing its manifest to Cargo. For example, run `cargo check --manifest-path memory/borrow/Cargo.toml`.
