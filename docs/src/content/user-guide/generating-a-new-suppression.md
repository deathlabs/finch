# Generating a New Suppression

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to generate [suppressions](../GLOSSARY.md#suppression) for a [scanner](../GLOSSARY.md#scanner).
It assumes the security team has published a [mappings file version](../GLOSSARY.md#mappings-file-version) for the target [environment](../GLOSSARY.md#environment) (e.g., development, test, or production).

## Using the CLI

**Step 1.** A tenant or a member of their security team downloads the published mappings file version for the target environment.

**Step 2.** They run Finch to generate a Grype configuration.
Set `MAPPINGS_FILE` to the path to the downloaded [mappings file](../GLOSSARY.md#mappings-file) and `OUTPUT_DIR` to the destination directory.

```bash
finch create \
  --mappings-file "$MAPPINGS_FILE" \
  --tool grype \
  --output-dir "$OUTPUT_DIR"
```

Finch checks the current date in UTC.
It generates suppressions only for [mappings](../GLOSSARY.md#mapping) whose [expiry](../GLOSSARY.md#expiry) is that date or later.
The `grype-suppression-report.json` file lists the [components](../GLOSSARY.md#component) and [controls](../GLOSSARY.md#control) that support each suppression.
Finch prints the generation summary as JSON by default. Use `--output-format yaml` to print the summary as YAML.

**Step 3.** They run Grype with the generated `grype-ignore.yaml` configuration.
Set `SCAN_TARGET` to the input to scan (e.g., `sbom:path/to/sbom.json`).

```bash
grype "$SCAN_TARGET" \
  --config "$OUTPUT_DIR/grype-ignore.yaml" \
  --show-suppressed
```

The demo below shows the same scan before and after Grype loads the generated configuration.
The `--show-suppressed` option keeps the suppressed [finding](../GLOSSARY.md#finding) visible for comparison.

![Finch suppression generation demo](assets/generate.gif)
