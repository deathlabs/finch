# Creating a Mappings File

This guide explains how [security teams](../GLOSSARY.md#security-team) can use Finch to create a [mappings file](../GLOSSARY.md#mappings-file). It assumes they already have a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan).

**Step 1.** The security team identifies the [environment](../GLOSSARY.md#environment) (e.g., development, test, or production) that the [mappings file](../GLOSSARY.md#mappings-file) will cover.

**Step 2.** The security team reviews the SSP to identify the [components](../GLOSSARY.md#component) and implemented [controls](../GLOSSARY.md#control) that apply to that environment.

**Step 3.** The [security team](../GLOSSARY.md#security-team) starts the [Terminal User Interface (TUI)](../GLOSSARY.md#tui) for Finch and loads their [SSP](../GLOSSARY.md#system-security-plan) using the command below.

```bash
finch start tui --ssp ssp.json
```

For each selected rule, the [security team](../GLOSSARY.md#security-team) chooses an implemented control.
They enter a [justification](../GLOSSARY.md#justification) and an [expiry](../GLOSSARY.md#expiry) date in YYYY-MM-DD format.
The demo below uses a fictional [SSP](../GLOSSARY.md#system-security-plan) to associate a ZAP rule with an implemented control and export `mappings.yaml`.

![Finch Terminal User Interface demo](assets/tui.gif)

**Step 4.** The security team publishes the first [mappings file version](../GLOSSARY.md#mappings-file-version). For example, they can commit the file to a GitHub or GitLab repository and tag the commit. The tag gives others a specific version of the file to download.
