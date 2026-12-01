# Proposing a Mappings File Schema Change

This guide explains how contributors can propose a change to the [mappings file](../GLOSSARY.md#mappings-file) schema.

**Step 1.** Describe the change and why Finch needs it. Include a small YAML example that conforms to the proposed schema. Explain whether Finch will still be able to read existing files.

**Step 2.** Review the current schema in `schema/mappings.schema.json` before updating the relevant types in `src/model.rs`. Update any validation or commands that depend on the fields you changed.

**Step 3.** After changing the model types, regenerate the JSON Schema from the repository root. Review the changes in `schema/mappings.schema.json` to check that the field names, types, and required fields match the proposal.

```bash
cargo run --quiet -- get schema > schema/mappings.schema.json
```

**Step 4.** Update any affected examples and tests. Cover valid and invalid files under the proposed schema, as well as existing files that should remain compatible.

**Step 5.** Run the tests and lint checks from the repository root. The schema tests check that the committed schema matches Finch’s output and that the example files conform to it.

```bash
cargo test --locked
make lint
```

**Step 6.** Update `CHANGELOG.md` for module changes and include the previous and new versions. Open a pull request with the generated schema and the related changes. Explain any edits people need to make to existing files.
