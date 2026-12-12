# Piscine Rust

My Rust Piscine exercises are grouped into ten quests. Each quest guide explains what I learned and links to its exercise crates. [Piscine Rust curriculum map](https://01map.tech/?node=Piscine+Rust)

| Quest | What I practiced |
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
