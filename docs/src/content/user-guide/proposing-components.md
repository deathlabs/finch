# Proposing Components

This guide explains how [tenants](../GLOSSARY.md#tenant) or their [security team](../GLOSSARY.md#security-team) can use Finch to propose a [component](../GLOSSARY.md#component) for review.
It assumes the security team has published the [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) and [mappings file](../GLOSSARY.md#mappings-file) for their [hosting platform](../GLOSSARY.md#hosting-platform).

**Step 1.** A tenant or a member of their security team downloads the SSP for their hosting platform.

**Step 2.** They download the mappings file for their hosting platform.

**Step 3.** They review the SSP to identify which implemented [controls](../GLOSSARY.md#control) the proposed component supports.

**Step 4.** They add the component to their local copy of the mappings file.

## Using the CLI

```bash
finch add component \
  --component-name "$COMPONENT_NAME" \
  --type service \
  --description "$DESCRIPTION" \
  --purpose "$PURPOSE"
```

## Using the MCP Server

[Connect your client](viewing-components.md#using-the-mcp-server) to the [MCP server](../GLOSSARY.md#mcp-server) with the local copy. Ask the client to call `add_component` with the name, type, description, and purpose.

<a id="submit-the-proposal"></a>

## Submitting the Proposal

**Step 5.** They propose the change to the security team. For example, they can open a GitHub pull request or a GitLab merge request.

**Step 6.** The security team reviews the proposal. They check that the component matches the entry in the SSP and applies to the [environment](../GLOSSARY.md#environment) (e.g., development, test, or production) in question.

**Step 7.** If the security team approves the proposal, they publish a new [mappings file version](../GLOSSARY.md#mappings-file-version).
