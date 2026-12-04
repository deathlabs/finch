# Proposing a New Control-to-Component Mapping

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to propose a [mapping](../GLOSSARY.md#mapping) from an implemented [control](../GLOSSARY.md#control) to a [component](../GLOSSARY.md#component) that supports it.
It assumes the security team has published the [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) and a [mappings file](../GLOSSARY.md#mappings-file) for the target [environment](../GLOSSARY.md#environment) (e.g., development, test, or production).
The component must already be in the file. See [Viewing Components](viewing-components.md) to find it.

## Propose a Control-to-Component Mapping

**Step 1.** A tenant or a member of their security team downloads the SSP.

**Step 2.** They download the mappings file.

**Step 3.** They review the SSP to identify an implemented control that the component supports in the target environment.

**Step 4.** They run `finch` to associate the control with the component in their local copy of the mappings file.

```bash
finch add control \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID"
```

**Step 5.** They propose the change to the security team.

**Step 6.** The security team reviews the proposal. They check that the SSP documents the component's support for the implemented control in the target environment.

**Step 7.** If the security team approves the proposal, they publish a new [mappings file version](../GLOSSARY.md#mappings-file-version).

## View Controls

To view a control that a component implements, specify the component name and [control ID](../GLOSSARY.md#control-id).

```bash
finch get control --component-name "WAF" --control "ac-2"
```

## View Rule-to-Component Mappings

To view a rule-to-component mapping, specify the component name, control ID, [scanner](../GLOSSARY.md#scanner) name, and rule ID.

```bash
finch get rule --component-name "WAF" --control "ac-2" --scanner "ZAP" --rule "10020"
```
