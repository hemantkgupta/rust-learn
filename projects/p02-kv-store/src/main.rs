//! A tiny REPL over the in-memory `KvStore` library.
//!
//! Commands:
//!   set <key> <value>
//!   get <key>
//!   del <key>
//!   help
//!   quit
//!
//! Run with: `cargo run -p p02-kv-store`

use kvstore::KvStore;
use std::io::{self, Write};

fn main() {
    let mut store = KvStore::new();
    println!("kv REPL — type `help` for commands, `quit` to exit.");

    loop {
        print!("kv> ");
        io::stdout().flush().expect("flush failed");

        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("read failed") == 0 {
            // EOF (Ctrl-D)
            println!();
            break;
        }

        // Split into at most 3 parts: command, key, and the rest as the value.
        let mut parts = line.trim().splitn(3, ' ');
        match parts.next() {
            Some("set") => match (parts.next(), parts.next()) {
                (Some(k), Some(v)) => {
                    store.set(k.to_string(), v.to_string());
                    println!("OK");
                }
                _ => println!("usage: set <key> <value>"),
            },
            Some("get") => match parts.next() {
                Some(k) => match store.get(k) {
                    Some(v) => println!("{v}"),
                    None => println!("(nil)"),
                },
                None => println!("usage: get <key>"),
            },
            Some("del") => match parts.next() {
                Some(k) => match store.remove(k) {
                    Ok(()) => println!("OK"),
                    Err(e) => println!("{e}"),
                },
                None => println!("usage: del <key>"),
            },
            Some("help") => {
                println!("commands: set <k> <v> | get <k> | del <k> | help | quit");
            }
            Some("quit") | Some("exit") => break,
            Some("") | None => {}
            Some(other) => println!("unknown command: {other} (try `help`)"),
        }
    }
}
