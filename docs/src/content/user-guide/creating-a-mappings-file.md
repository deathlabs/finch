# Creating a Mappings File

This [user](../GLOSSARY.md#user) flow is focused on the [security team](../GLOSSARY.md#security-team) user persona and assumes they have a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) for their [hosting platform](../GLOSSARY.md#hosting-platform).

**Step 1.** The security team identifies the [environment](../GLOSSARY.md#environment) (e.g., development, test, or production) that the [mappings file](../GLOSSARY.md#mappings-file) will cover.

**Step 2.** The security team reviews the SSP to identify the [components](../GLOSSARY.md#component) and implemented [controls](../GLOSSARY.md#control) that apply to that environment.

**Step 3.** The security team creates a mappings file in the [Terminal User Interface (TUI)](../GLOSSARY.md#tui). They run the following command to open the TUI and load the SSP.

```bash
finch start tui --ssp ssp.json
```

For each selected rule, the security team chooses an implemented control. They enter a [justification](../GLOSSARY.md#justification) and an [expiry](../GLOSSARY.md#expiry) date in YYYY-MM-DD format.

The demo below uses a fictional system security plan to associate a ZAP rule with an implemented control and export `mappings.yaml`.

![Finch Terminal User Interface demo](assets/tui.gif)

**Step 4.** The security team publishes the first [mappings file version](../GLOSSARY.md#mappings-file-version). For example, they can commit the file to a GitHub or GitLab repository and tag the commit. The tag gives others a specific version of the file to download.
