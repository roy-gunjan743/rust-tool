use clap::{Parser, Subcommand};
use rust_pro_1::*;

#[derive(Parser)]
#[command(name = "RustPro1")]
#[command(about = "A professional Rust CLI toolkit with 12+ features", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Greet { name: String },
    Add { a: i32, b: i32 },
    Subtract { a: i32, b: i32 },
    Multiply { a: i32, b: i32 },
    Divide { a: i32, b: i32 },
    Factorial { n: u64 },
    IsPrime { n: u64 },
    Fibonacci { n: u64 },
    Reverse { text: String },
    Uppercase { text: String },
    Lowercase { text: String },
    CountWords { text: String },
    UniqueWords { text: String },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Greet { name } => println!("{}", greet(&name)),
        Commands::Add { a, b } => println!("{} + {} = {}", a, b, add(a, b)),
        Commands::Subtract { a, b } => println!("{} - {} = {}", a, b, subtract(a, b)),
        Commands::Multiply { a, b } => println!("{} * {} = {}", a, b, multiply(a, b)),
        Commands::Divide { a, b } => match divide(a, b) {
            Some(result) => println!("{} / {} = {}", a, b, result),
            None => println!("Cannot divide by zero."),
        },
        Commands::Factorial { n } => println!("{}! = {}", n, factorial(n)),
        Commands::IsPrime { n } => println!("{} is {}a prime number.", n, if is_prime(n) { "" } else { "not " }),
        Commands::Fibonacci { n } => println!("Fibonacci({}) = {}", n, fibonacci(n)),
        Commands::Reverse { text } => println!("{}", reverse_string(&text)),
        Commands::Uppercase { text } => println!("{}", to_uppercase(&text)),
        Commands::Lowercase { text } => println!("{}", to_lowercase(&text)),
        Commands::CountWords { text } => println!("Word count: {}", count_words(&text)),
        Commands::UniqueWords { text } => println!("Unique word count: {}", unique_words(&text)),
    }
}
