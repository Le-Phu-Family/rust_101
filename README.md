# Rust 101

Four small programs for learning Rust, from borrowing a value to running a neural network on the CPU.

## Run the examples

Use a Rust toolchain with Cargo and support for the 2024 edition. Run these commands from the repository root.

| Example | Command | What to look for |
| --- | --- | --- |
| [References](src/main.rs) | `cargo run --bin rust_101` | Dereference `&y` for a comparison, then print `The value of c is: 10`. |
| [Option and Result](src/bin/option.rs) | `cargo run --bin option` | Compare four ways to handle invalid input using `?`, `and_then`, `ok_or` and `ok_or_else`. |
| [Threads](src/bin/concurrent.rs) | `cargo run --bin concurrent` | Watch two threads print messages. The main thread can exit before the other thread finishes. |
| [Candle](candle_core_101/src/main.rs) | `cargo run --manifest-path candle_core_101/Cargo.toml` | Pass a random input through two matrix multiplications with a ReLU activation in between. |

The root package has three binaries, so choose one with `--bin`. The commented snippets in [src/main.rs](src/main.rs) cover additional topics such as ownership, collections and structs.

## Try different inputs

In [src/bin/option.rs](src/bin/option.rs), change the string returned by `get_input()` and rerun `cargo run --bin option`.

- `"x"` (default) fails to parse as an integer. The error messages are expected.
- `"16"` produces `4` in all four implementations.
- `"15"` parses successfully but fails the perfect-square check.

## Candle on CPU

The [Candle example](candle_core_101/Cargo.toml) is a separate Cargo package. Its first build needs network access to fetch Candle from GitHub and download its dependencies unless they are already cached.

```text
Input [1, 784] → MatMul [784, 100] → ReLU → MatMul [100, 10] → Output [1, 10]
```

The input and weights are random. The program prints the output shape and data type. It does not train a model or predict a digit.

```text
Digit Tensor[dims 1, 10; f32] digit
```
