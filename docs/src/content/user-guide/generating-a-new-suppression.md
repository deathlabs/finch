# Generating a New Suppression

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to generate [suppressions](../GLOSSARY.md#suppression) for a [scanner](../GLOSSARY.md#scanner).
It assumes the security team has published a [mappings file version](../GLOSSARY.md#mappings-file-version) for the target [environment](../GLOSSARY.md#environment) (e.g., development, test, or production).
The demo uses the earlier Go version of Finch. Suppression generation is pending in the Rust rewrite.

**Step 1.** A tenant or a member of their security team configures their pipeline to download the published mappings file version for the target environment.

**Step 2.** The pipeline runs Finch to generate a Grype configuration.
Set `MAPPINGS_FILE` to the path to the downloaded [mappings file](../GLOSSARY.md#mappings-file) and `OUTPUT_DIR` to the destination directory.

```bash
finch generate \
  --mappings "$MAPPINGS_FILE" \
  --tool grype \
  --output-dir "$OUTPUT_DIR"
```

**Step 3.** The pipeline passes the generated `grype-ignore.yaml` file to Grype.
Set `SCAN_TARGET` to the input to scan (e.g., `sbom:path/to/sbom.json`).

```bash
grype "$SCAN_TARGET" \
  --config "$OUTPUT_DIR/grype-ignore.yaml" \
  --show-suppressed
```

The demo below shows the same scan before and after Grype loads the generated configuration.
The `--show-suppressed` option keeps the suppressed [finding](../GLOSSARY.md#finding) visible for comparison.

![Finch suppression generation demo](assets/generate.gif)
