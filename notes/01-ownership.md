# Notes: Ownership & Borrowing

> Template for how to keep notes: explain it in your own words, write the smallest
> code that proves you understand it, and record the mistake the compiler caught.

## The three rules

1. Each value has exactly one **owner**.
2. When the owner goes out of scope, the value is **dropped** (freed).
3. There can be many **immutable** borrows (`&T`) **or** one **mutable** borrow
   (`&mut T`) — never both at once.

## Move vs Copy

- Types on the heap (`String`, `Vec<T>`) **move** on assignment — the source is
  invalidated. This is how Rust avoids double-frees without a GC.
- Small `Copy` types (`u32`, `bool`, `char`, fixed arrays of `Copy`) are bit-copied;
  the original stays valid.

```rust
let a = String::from("hi");
let b = a;          // a is MOVED into b
// println!("{a}"); // ❌ compile error: borrow of moved value

let x = 5;
let y = x;          // i32 is Copy
println!("{x} {y}"); // ✅ both valid
```

## Why this matters for distributed systems

Ownership is the foundation for **fearless concurrency** (Phase 2): the same rules
that prevent use-after-free in single-threaded code prevent data races across
threads, checked at compile time. The `Send`/`Sync` traits build directly on this.

## Things the compiler taught me

- _(fill in as you hit borrow-checker errors — these are the real lessons)_
