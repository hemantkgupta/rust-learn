//! Phase 1 warm-up: the classic guessing game from The Rust Book ch. 2.
//!
//! Concepts: `loop`, `match`, shadowing, `Result` handling, external crates.
//! Run with: `cargo run -p p01-guessing-game`

use rand::Rng;
use std::cmp::Ordering;
use std::io::{self, Write};

fn main() {
    println!("Guess the number! (1–100)");

    let secret = rand::thread_rng().gen_range(1..=100);

    loop {
        print!("Your guess: ");
        // stdout is line-buffered; flush so the prompt shows before we block on input.
        io::stdout().flush().expect("failed to flush stdout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line");

        // Shadowing: reuse the name `guess` with a parsed type.
        // `match` on the parse result instead of unwrapping lets us skip bad input.
        let guess: u32 = match input.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("  …that's not a number, try again.");
                continue;
            }
        };

        match guess.cmp(&secret) {
            Ordering::Less => println!("  too small!"),
            Ordering::Greater => println!("  too big!"),
            Ordering::Equal => {
                println!("  you got it! 🎉");
                break;
            }
        }
    }
}
