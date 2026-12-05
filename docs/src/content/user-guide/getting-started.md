# Getting Started

This guide explains how to install Finch on 64-bit x86 Linux from the [latest GitHub release](https://github.com/deathlabs/finch/releases/latest). To install from source, follow the [developer guide](../developer-guide/getting-started.md#build-and-test-finch).

<a id="installation"></a>

## Installing Finch

**Step 1.** Download the Finch binary.

```bash
curl --fail --location --output finch-linux-amd64 \
  https://github.com/deathlabs/finch/releases/latest/download/finch-linux-amd64
```

**Step 2.** Install the binary in `$HOME/.local/bin`.

```bash
install -Dm755 finch-linux-amd64 "$HOME/.local/bin/finch"
```

**Step 3.** Add the installation directory to `PATH` for your current shell.

```bash
export PATH="$HOME/.local/bin:$PATH"
```

**Step 4.** Verify

```bash
finch --version
```
