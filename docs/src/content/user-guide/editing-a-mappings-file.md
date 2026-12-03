# Editing a Mappings File

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to delete [components](../GLOSSARY.md#component), [controls](../GLOSSARY.md#control), and rule-to-component [mappings](../GLOSSARY.md#mapping) from a [mappings file](../GLOSSARY.md#mappings-file).
The examples show when deleting one entry also removes others.

Use `finch delete --mappings-file PATH` to edit a file other than `mappings.yaml`.
If you omit `-f` when Finch requires it, Finch rejects the deletion and reports the dependencies.

## Delete a Component

To delete a component with implemented controls, use `-f`.
This option also deletes all controls and mappings for that component.

```bash
finch delete component \
  --component-name "$COMPONENT_NAME" \
  -f
```

## Delete a Control

To delete a control with dependent rule-to-component mappings, use `-f`.
This option also deletes the rule-to-component mappings that cite the control on the specified component.

```bash
finch delete control \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  -f
```

## Delete a Rule-to-Component Mapping

To delete a rule-to-component mapping, specify the component, [control ID](../GLOSSARY.md#control-id), [scanner](../GLOSSARY.md#scanner), and rule ID.

```bash
finch delete rule \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  --scanner "$SCANNER" \
  --rule "$RULE_ID"
```
