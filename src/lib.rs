
pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to your easy and useful Rust project.", name)
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

pub fn divide(a: i32, b: i32) -> Option<f64> {
    if b == 0 {
        None
    } else {
        Some(a as f64 / b as f64)
    }
}

pub fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

pub fn is_prime(n: u64) -> bool {
    if n <= 1 {
        return false;
    }
    for i in 2..=((n as f64).sqrt() as u64) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

pub fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

pub fn to_uppercase(s: &str) -> String {
    s.to_uppercase()
}

pub fn to_lowercase(s: &str) -> String {
    s.to_lowercase()
}

pub fn count_words(s: &str) -> usize {
    s.split_whitespace().count()
}

pub fn unique_words(s: &str) -> usize {
    use std::collections::HashSet;
    let set: HashSet<&str> = s.split_whitespace().collect();
    set.len()
}
