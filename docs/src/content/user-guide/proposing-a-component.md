# Proposing a Component

This [user](../GLOSSARY.md#user) flow assumes the [security team](../GLOSSARY.md#security-team) has published the [hosting platform's](../GLOSSARY.md#hosting-platform) [System Security Plan](../GLOSSARY.md#system-security-plan) (SSP) so users can reference it. It also assumes the security team has [created and published](creating-a-mappings-file.md) a [mappings file](../GLOSSARY.md#mappings-file) for the hosting platform.

**Step 1.** A user downloads the SSP for their hosting platform.

**Step 2.** The user downloads the mappings file for their hosting platform.

**Step 3.** The user reviews the SSP to identify which implemented [controls](../GLOSSARY.md#control) the [component](../GLOSSARY.md#component) they want to propose addresses.

**Step 4.** The user adds the component to their local copy of the mappings file.

```bash
finch add --mappings-file mappings.yaml component \
  --component-name "$COMPONENT_NAME" \
  --type service \
  --description "$DESCRIPTION" \
  --purpose "$PURPOSE"
```

**Step 5.** The user proposes the change to the security team. For example, they can open a GitHub pull request or a GitLab merge request.

**Step 6.** The security team reviews the proposal. They check that the component matches the entry in the SSP and applies to the [environment](../GLOSSARY.md#environment) (e.g., development, test, or production) in question.

**Step 7.** If the security team approves the proposal, they publish a new [mappings file version](../GLOSSARY.md#mappings-file-version).
