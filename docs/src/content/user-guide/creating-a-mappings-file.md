# Creating a Mappings File

This guide explains how [security teams](../GLOSSARY.md#security-team) can use Finch to create a [mappings file](../GLOSSARY.md#mappings-file). It assumes they already have a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan).
To try this workflow with an example, [generate a draft SSP](generating-an-ssp.md).

**Step 1.** The security team identifies the [environment](../GLOSSARY.md#environment) (e.g., development, test, or production) that the mappings file will cover.

**Step 2.** The security team reviews the SSP to identify the [components](../GLOSSARY.md#component) and implemented [controls](../GLOSSARY.md#control) that apply to that environment.

**Step 3.** The security team starts the [Terminal User Interface (TUI)](../GLOSSARY.md#tui) with the SSP path in `--ssp`.

```bash
finch start tui --ssp ssp.json
```

When the TUI for Finch is started, users will eventually be asked to enter the [scanner](../GLOSSARY.md#scanner) rule IDs (e.g., ZAP rule ID `10020`) they want to map to the component they are creating.
To choose IDs from a list, load a rule file with `--rules-file-zap` or `--rules-file-grype`. This example loads ZAP rule IDs.

```bash
finch start tui --ssp ssp.json --rules-file-zap zap-rules.txt
```

Finch also supports including multiple rule files.

```bash
finch start tui \
  --ssp ssp.json \
  --rules-file-zap zap-rules.txt \
  --rules-file-grype grype-rules.txt
```

Put one ID on each line. Use numeric rule IDs for ZAP and vulnerability IDs for Grype.
Finch ignores blank lines and `#` comments. To show the snapshot date, add a line such as `# snapshot-date=2026-12-04`.

Finch opens at **Part 1. Create a Component**.
In **Part 2. Map Controls to Component**, select at least one implemented control to continue.
In **Part 3. Map Rules to Component**, type an ID prefix in Step 2 to filter the list from a rule file. Press **Tab** to switch to manual entry.

For each selected rule, the security team chooses the implemented control that supports the rule-to-component [mapping](../GLOSSARY.md#mapping).
They enter a [justification](../GLOSSARY.md#justification) and an [expiry](../GLOSSARY.md#expiry) date in YYYY-MM-DD format.
The expiry must be on or after the current UTC date.
The demo below uses a fictional SSP to map a ZAP rule to a component and export `mappings.yaml`.

![Finch Terminal User Interface demo](assets/tui.gif)

**Step 4.** The security team publishes the first [mappings file version](../GLOSSARY.md#mappings-file-version). For example, they can commit the file to a GitHub or GitLab repository and tag the commit. The tag gives others a specific version of the file to download.
