# Exercises

Tiny, single-concept drills. The rule: **if you can't write a 20-line program that
demonstrates a concept, you don't understand it yet.**

Two ways to use this folder:

1. **Rustlings** (recommended for Phase 1) — install and run the official set:
   ```bash
   cargo install rustlings
   rustlings init        # creates a rustlings/ dir of exercises
   rustlings watch       # interactive, re-tests on save
   ```

2. **Your own scratch programs** — drop a `something.rs` here and run it standalone:
   ```bash
   rustc exercises/lifetimes_demo.rs -o /tmp/demo && /tmp/demo
   ```
   Or, for anything needing dependencies, make it a quick workspace member.

## Suggested drills (Phase 1)

- [ ] A function that returns the longer of two `&str` (forces explicit lifetimes)
- [ ] A `Shape` trait with `area()`, implemented by `Circle`/`Square`, used via `dyn`
- [ ] Parse a `Vec<String>` of numbers, summing with iterator adapters, handling errors
- [ ] A generic `max<T: PartialOrd>(items: &[T]) -> Option<&T>`
- [ ] Demonstrate `Rc<RefCell<T>>` building a small graph — then note why you'd avoid it
