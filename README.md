# rust-learn

Learning Rust from scratch, with the end goal of building **distributed systems**.

This repo is both a study log (theory notes) and a workspace of hands-on projects
that climb from "hello world" to a Raft-backed replicated key-value store.

## How this repo is organized

| Path | What's in it |
|------|--------------|
| [`PLAN.md`](PLAN.md) | The full curriculum: phases, theory, hands-on milestones, resources |
| [`notes/`](notes/) | My theory notes, one file per topic |
| [`exercises/`](exercises/) | Small drills to internalize a single concept |
| [`projects/`](projects/) | Milestone projects, each a Cargo crate in the workspace |

## Getting started

```bash
# Toolchain (already pinned in rust-toolchain.toml)
rustup default stable

# Build everything in the workspace
cargo build

# Run a specific project
cargo run -p p01-guessing-game

# Test everything
cargo test
```

## Progress

Track progress in [`PLAN.md`](PLAN.md) by checking off boxes as you go.

- [x] Phase 0 — Setup & tooling
- [ ] Phase 1 — Rust core
- [ ] Phase 2 — Concurrency
- [ ] Phase 3 — Async Rust
- [ ] Phase 4 — Networking & serialization
- [ ] Phase 5 — Distributed systems
