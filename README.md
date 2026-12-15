# Rust 101

Four independent Cargo packages for learning Rust through small programs, tests, a command-line search tool, and a neural network example.

## Project structure

Each package has its own `Cargo.toml` and `Cargo.lock`. The tree below highlights the source files.

```text
rust_101/
├── programming/src/               # Rust fundamentals
│   ├── main.rs                    # Parse integers and inspect Result
│   └── bin/
│       ├── option.rs              # Option and Result
│       ├── own_and_borrow.rs      # Ownership, Copy, and Clone
│       ├── closures.rs            # Closures and iterators
│       ├── smart_pointers.rs      # Box and trait objects
│       └── concurrent.rs          # Threads
├── automated_test/
│   ├── src/lib.rs                 # add_two and unit tests
│   └── tests/integration_test.rs  # Test the public API
├── minigrep/
│   ├── src/main.rs                # CLI arguments and file handling
│   ├── src/lib.rs                 # Case-sensitive text search
│   └── poem.txt                   # Sample input
└── candle_core_101/
    └── src/main.rs                # Neural network forward pass on CPU
```

## Installation

Install stable Rust and Cargo with [rustup](https://rust-lang.org/tools/install/). On Windows, use the installer linked there. On Linux, macOS, or WSL, run

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Reopen your terminal and check `rustc --version` and `cargo --version`.

Only the Candle example uses external crates. Cargo automatically fetches `candle-core` from GitHub and downloads its dependencies on the first build.

## Quick start

Run any command from the repository root.

```sh
cargo run --manifest-path programming/Cargo.toml --bin rust_101
cargo test --manifest-path automated_test/Cargo.toml
cargo run --manifest-path minigrep/Cargo.toml -- nobody minigrep/poem.txt
cargo run --manifest-path candle_core_101/Cargo.toml
```

To run another exercise, replace `rust_101` after `--bin` with a filename from `programming/src/bin/` without the `.rs` extension, such as `option`.
