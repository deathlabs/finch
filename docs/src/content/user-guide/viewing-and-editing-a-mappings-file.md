# Viewing and Editing a Mappings File

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to view and edit [components](../GLOSSARY.md#component), [controls](../GLOSSARY.md#control), and rule-to-component [mappings](../GLOSSARY.md#mapping).
The examples show when deleting one entry also removes others.

The `finch get` commands print JSON by default.
Use `-o yaml` or `--output-format yaml` to print YAML.
Use `--mappings-file PATH` to read a [mappings file](../GLOSSARY.md#mappings-file) other than `mappings.yaml`.

If you omit `-f` when Finch requires it, Finch rejects the deletion and lists the dependent entries.

## Components

### View a Component

Print a component with its implemented controls and rule-to-component mappings.

```bash
finch get component \
  --component-name "$COMPONENT_NAME"
```

### Delete a Component

To delete a component with implemented controls, use `-f`.
This option also deletes all controls and mappings for that component.

```bash
finch delete component \
  --component-name "$COMPONENT_NAME" \
  -f
```

## Controls

### View a Control

Print the stored ID of an implemented control.

```bash
finch get control \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID"
```

### Delete a Control

To delete a control with dependent rule-to-component mappings, use `-f`.
This option also deletes the rule-to-component mappings that cite the control on the specified component.

```bash
finch delete control \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  -f
```

## Rule-to-Component Mappings

### View a Rule-to-Component Mapping

Print the rule-to-component mapping for the specified [scanner](../GLOSSARY.md#scanner) and control.

```bash
finch get rule \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  --scanner "$SCANNER" \
  --rule "$RULE_ID"
```

### Delete a Rule-to-Component Mapping

To delete a rule-to-component mapping, specify the component, control, scanner, and rule ID.

```bash
finch delete rule \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  --scanner "$SCANNER" \
  --rule "$RULE_ID"
```
