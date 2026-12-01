# Getting Started

This guide explains how to build, test, and lint Finch.

## Build and Test Finch

Run the commands below from the Finch repository root.

**Step 1.** Install Make. 

**Step 2.** Install Rust and Cargo using [the instructions maintained by the Rust community](https://doc.rust-lang.org/cargo/getting-started/installation.html). 

**Step 2.** Build and install Finch.

```bash
make build
```

**Step 3.** Run the tests.

```bash
cargo test --locked
```

**Step 4.** Check formatting and run Clippy.

```bash
make lint
```
