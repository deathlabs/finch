# Proposing a New Rule-to-Component Mapping

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to propose a rule-to-component [mapping](../GLOSSARY.md#mapping) for review.
It assumes the security team has published the [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) and a [mappings file](../GLOSSARY.md#mappings-file) for the target [environment](../GLOSSARY.md#environment) (e.g., development, test, or production).
The [component](../GLOSSARY.md#component) must already be in the file.

**Step 1.** A tenant or a member of their security team downloads the SSP.

**Step 2.** They download the mappings file.

**Step 3.** They review the SSP to identify an implemented [control](../GLOSSARY.md#control) that mitigates the [risk](../GLOSSARY.md#risk) associated with the [scanner](../GLOSSARY.md#scanner) rule.

**Step 4.** They add the rule to their local copy of the mappings file. The component must already list the control.
They provide a [justification](../GLOSSARY.md#justification) for how the control mitigates the risk.
They set the [expiry](../GLOSSARY.md#expiry) to the current UTC date or a later date in YYYY-MM-DD format.

## Using the CLI

```bash
finch add rule \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  --scanner "$SCANNER" \
  --rule "$RULE_ID" \
  --justification "$JUSTIFICATION" \
  --expiry "$EXPIRY_DATE"
```

## Using the MCP Server

[Connect your client](viewing-components.md#using-the-mcp-server) to the [MCP server](../GLOSSARY.md#mcp-server) with the local copy. Ask the client to call `add_rule` with the component name, control, scanner, rule ID, justification, and expiry.

<a id="submit-the-proposal"></a>

## Submitting the Proposal

**Step 5.** They propose the change to the security team.

**Step 6.** The security team reviews the proposal. They check that the SSP documents the control as implemented and that the control mitigates the risk associated with the scanner rule.

**Step 7.** If the security team approves the proposal, they publish a new [mappings file version](../GLOSSARY.md#mappings-file-version).
