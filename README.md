
# RustPro1: Professional CLI Toolkit

This project is a professional-level Rust CLI toolkit with 12+ features for developers. It is modular, extensible, and production-ready.

## Features
- Greet users
- Add, subtract, multiply, divide numbers
- Calculate factorial
- Check if a number is prime
- Compute Fibonacci numbers
- Reverse a string
- Convert text to uppercase/lowercase
- Count words in a string
- Count unique words in a string

## Getting Started

1. **Build the project:**
   ```powershell
   cargo build
   ```
2. **Run the project:**
   ```powershell
   cargo run -- --help
   ```

## Usage Examples

Greet a user:
```powershell
cargo run -- greet Alice
```

Add two numbers:
```powershell
cargo run -- add 2 3
```

Check if a number is prime:
```powershell
cargo run -- is-prime 17
```

Reverse a string:
```powershell
cargo run -- reverse "Hello World"
```

See all commands:
```powershell
cargo run -- --help
```

## Project Structure
- `src/main.rs`: CLI entry point (uses `clap`)
- `src/lib.rs`: Core logic and features

## Extending
- Add new modules in `src/` and import them in `main.rs` or `lib.rs` as needed.

## Requirements
- [Rust](https://www.rust-lang.org/tools/install)

## License
MIT
