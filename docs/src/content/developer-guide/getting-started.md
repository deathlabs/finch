# Getting Started

This guide explains how to build, test, and lint Finch.

## Build and Test Finch

Run the commands below from the Finch repository root.

**Step 1.** Install Make and the stable Rust toolchain with Cargo, rustfmt, and Clippy.
The toolchain must support the Rust 2024 edition.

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
