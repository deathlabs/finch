# Proposing a Mappings File Schema Change

This guide explains how contributors can propose a change to the [mappings file](../GLOSSARY.md#mappings-file) schema.

**Step 1.** Describe the change and why Finch needs it. Include a small YAML example that conforms to the proposed schema. Explain whether Finch will still be able to read existing files.

**Step 2.** Review the [current schema](mappings-file-schema.md) and `mappings.schema.json`.

**Step 3.** Update the relevant types in `src/model.rs`. Update related validation and commands.

**Step 4.** Regenerate the JSON Schema and its Markdown page from the repository root.

```bash
make schema
```

Review both generated files. Check that their fields, types, and required fields match the proposal.

**Step 5.** Update affected examples and tests. Cover valid and invalid files. Include existing files that must remain compatible.

**Step 6.** Run the tests and lint checks from the repository root. The tests compare the JSON Schema with Finch's output.

```bash
cargo test --locked
make lint
```

**Step 7.** Update `CHANGELOG.md` for code changes. Include the previous and new versions.

Open a pull request with the generated files and related changes. Explain required edits to existing files.
