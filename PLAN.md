# Rust → Distributed Systems: Learning Plan

A phased plan tuned for an experienced backend developer. Each phase pairs
**theory** (read + take notes in `notes/`) with **hands-on** (build something in
`projects/` or `exercises/`). The whole arc lands you at a Raft-backed replicated
key-value store — the canonical "I can build distributed systems in Rust" capstone.

Estimated pace for a working dev putting in ~6–8 focused hours/week: **~14–18 weeks**.
Go faster where you have prior intuition (error handling, generics, networking),
slower where Rust is genuinely novel (ownership, lifetimes, async, `Send`/`Sync`).

> **The one rule:** fight the borrow checker with code, not with reading. Every
> concept gets a tiny program. The compiler is the best teacher you'll have.

---

## Phase 0 — Setup & tooling ✅

**Goal:** a working, ergonomic Rust environment.

- [x] Install toolchain via `rustup`, set `stable` default
- [x] This repo as a Cargo workspace
- [ ] Editor: VS Code + `rust-analyzer`, or your IDE's Rust plugin
- [ ] Learn the daily commands: `cargo build`, `run`, `test`, `check`, `clippy`, `fmt`
- [ ] Skim the [Cargo Book](https://doc.rust-lang.org/cargo/) intro

**Daily-driver commands:**
```bash
cargo check          # fast type-check, no codegen — your inner loop
cargo clippy         # lints; treat warnings as teaching moments
cargo fmt            # auto-format
cargo test           # run tests + doctests
cargo run -p <crate> # run a workspace member
```

---

## Phase 1 — Rust core (the language)

**Goal:** read and write idiomatic Rust; be comfortable with the ownership model.

### Theory
- [ ] Ownership, borrowing, moves, `Copy` vs `Clone`
- [ ] References & lifetimes (the *why*, not just the syntax)
- [ ] Structs, enums, pattern matching, `Option`/`Result`
- [ ] Error handling: `?`, `Result`, custom errors (`thiserror`, `anyhow`)
- [ ] Traits, generics, trait objects (`dyn`), associated types
- [ ] Collections: `Vec`, `HashMap`, `String` vs `&str`, slices
- [ ] Closures, iterators, and the iterator adapters
- [ ] Modules, crates, visibility, the workspace layout
- [ ] Smart pointers: `Box`, `Rc`, `RefCell` (and why you'll mostly avoid the last two)

### Hands-on
- [ ] **Rustlings** — work the whole set (`rustlings`), it's the fastest way to drill syntax
- [ ] `projects/p01-guessing-game` — the classic warm-up (I/O, `match`, loops)
- [ ] `projects/p02-kv-store` — an in-memory KV store: `HashMap`, ownership, `Result`, a CLI
- [ ] `exercises/` — write a tiny program for each "aha" (lifetimes, trait objects, etc.)

### Resources
- [The Rust Book](https://doc.rust-lang.org/book/) — read ch. 1–13, 15. The canonical text.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — runnable companion
- [Rustlings](https://github.com/rust-lang/rustlings) — exercises with a test runner
- [Comprehensive Rust (Google)](https://google.github.io/comprehensive-rust/) — fast, dense

---

## Phase 2 — Concurrency (shared-memory)

**Goal:** the fearless-concurrency story; understand what `Send`/`Sync` buy you.

### Theory
- [ ] Threads, `thread::spawn`, `JoinHandle`
- [ ] `move` closures and ownership across threads
- [ ] `Arc<T>` (shared ownership) + `Mutex<T>`/`RwLock<T>` (interior mutability)
- [ ] `Send` and `Sync` marker traits — the heart of why this is "fearless"
- [ ] Channels: `std::sync::mpsc`, and `crossbeam` channels
- [ ] Atomics & memory ordering (read for awareness; reach for them rarely)
- [ ] Data-race freedom at compile time vs. logical races/deadlocks (still your job)

### Hands-on
- [ ] `projects/p03-threadpool` — build a thread pool + a multithreaded TCP server
      (this is the final project from the Rust Book ch. 20; do it from scratch)
- [ ] Extend `p02-kv-store` to be thread-safe with `Arc<Mutex<…>>`
- [ ] Producer/consumer with channels; measure contention under load

### Resources
- The Rust Book ch. 16 & 20
- [Rust Atomics and Locks (Mara Bos)](https://marabos.nl/atomics/) — free, *the* book on this
- [`crossbeam`](https://docs.rs/crossbeam/) docs

---

## Phase 3 — Async Rust

**Goal:** understand futures, `async`/`await`, and the Tokio runtime deeply enough
to debug them. This is the gateway to networked/distributed code.

### Theory
- [ ] `Future` trait, polling, and the executor model (what `.await` actually does)
- [ ] `async`/`await` syntax; `async fn` desugaring
- [ ] The Tokio runtime: tasks, `spawn`, the scheduler, blocking vs async
- [ ] `Pin`, `Unpin` (conceptual awareness — you rarely write `Pin` by hand)
- [ ] Async synchronization: `tokio::sync` (`Mutex`, `mpsc`, `oneshot`, `broadcast`, `Notify`)
- [ ] Cancellation, `select!`, timeouts, and structured concurrency patterns
- [ ] Why you don't hold a `std::Mutex` across `.await`

### Hands-on
- [ ] Work through the **Tokio tutorial** end to end (build the mini-Redis "Hello Tokio")
- [ ] `projects/p04-async-kv` — re-implement the KV store as an async TCP server
      (a tiny Redis: `GET`/`SET`/`DEL` over a line protocol, many concurrent clients)
- [ ] Add graceful shutdown with `select!` + a `broadcast` channel

### Resources
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial) — do all of it
- [Asynchronous Programming in Rust (the async book)](https://rust-lang.github.io/async-book/)
- [`tokio` docs](https://docs.rs/tokio/) — read the runtime & sync module pages

---

## Phase 4 — Networking & serialization

**Goal:** the wire-level toolkit distributed systems are built from.

### Theory
- [ ] TCP/UDP with `tokio::net`; framing (length-prefixed, delimited) via `tokio-util` codecs
- [ ] Serialization: `serde` (JSON for debugging, `bincode`/`prost` for the wire)
- [ ] RPC: gRPC via [`tonic`](https://github.com/hyperium/tonic) + protobuf (`prost`)
- [ ] Observability: structured logging with `tracing`, spans, `tracing-subscriber`
- [ ] Error handling at scale: `thiserror` for libraries, `anyhow` for binaries
- [ ] Time, retries, backoff, idempotency — the realities of unreliable networks

### Hands-on
- [ ] `projects/p05-grpc-kv` — expose the KV store over gRPC with `tonic`; write a client
- [ ] Add `tracing` throughout; emit spans per request
- [ ] Define a clean protobuf service contract; version it

### Resources
- [`tonic` examples](https://github.com/hyperium/tonic/tree/master/examples)
- [`serde` docs](https://serde.rs/), [`tracing` docs](https://docs.rs/tracing/)
- [Prost (protobuf)](https://github.com/tokio-rs/prost)

---

## Phase 5 — Distributed systems (the goal)

**Goal:** build the real thing. Replication, consensus, fault tolerance — in Rust.

### Theory (read alongside building)
- [ ] Failure models, the network is unreliable, partial failure, timeouts
- [ ] Replicated state machines & the replicated log
- [ ] Leader election, log replication, safety vs liveness
- [ ] **Raft** — read the paper, twice (linked below)
- [ ] Linearizability vs eventual consistency; read/write quorums
- [ ] Membership changes, snapshotting, log compaction
- [ ] Testing distributed systems: deterministic simulation, fault injection

### Hands-on (capstone ladder)
- [ ] **PingCAP Talent Plan (`talent-plan`)** — the `talent-plan/courses/rust` track
      builds a production-style KV store (`kvs`) step by step, then a distributed
      version. This is the single best guided path for your goal.
- [ ] `projects/p06-raft` — implement Raft leader election + log replication from the
      paper. Start single-node, add peers, then crash/partition tests.
- [ ] `projects/p07-distributed-kv` — capstone: a replicated KV store on top of your
      Raft, with a client that survives leader failover.
- [ ] (Stretch) Run [MIT 6.5840 (formerly 6.824)](https://pdos.csail.mit.edu/6.824/)
      labs — they're in Go, but porting the Raft lab to Rust is an elite exercise.

### Resources
- [In Search of an Understandable Consensus Algorithm (Raft paper)](https://raft.github.io/raft.pdf)
- [The Raft site](https://raft.github.io/) — visualization + paper + implementations list
- [PingCAP Talent Plan](https://github.com/pingcap/talent-plan)
- [MIT 6.5840 Distributed Systems](https://pdos.csail.mit.edu/6.824/) — lectures are free
- [Designing Data-Intensive Applications (Kleppmann)](https://dataintensive.net/) — the bible
- Existing Rust implementations to read *after* you try yourself:
  [`tikv/raft-rs`](https://github.com/tikv/raft-rs), [`openraft`](https://github.com/databendlabs/openraft)

---

## How to study (meta)

1. **Read a little, build a lot.** Cap reading at ~30% of your time.
2. **Every concept gets a program.** If you can't make a 20-line example of it, you
   don't understand it yet. Put those in `exercises/`.
3. **Keep notes in your own words** in `notes/`. Re-explaining is how it sticks.
4. **Let the compiler teach.** `cargo clippy` and error messages are a curriculum.
5. **Commit often.** Each green test or working feature is a commit. The git log
   becomes your progress journal.
6. **Don't skip the capstone.** Reading about Raft and implementing Raft are
   different universes. The gap between them is exactly the skill you want.
