# Viewing a Mappings File

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to view entries in a [mappings file](../GLOSSARY.md#mappings-file).

The `finch get` commands print JSON by default.
Use `-o yaml` or `--output-format yaml` to print YAML.
Use `--mappings-file PATH` to read a file other than `mappings.yaml`.

## View a Component

Print a [component](../GLOSSARY.md#component) with its implemented [controls](../GLOSSARY.md#control) and rule-to-component [mappings](../GLOSSARY.md#mapping).

```bash
finch get component \
  --component-name "$COMPONENT_NAME"
```

## View a Control

Print the stored [control ID](../GLOSSARY.md#control-id) of an implemented control.

```bash
finch get control \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID"
```

## View a Rule-to-Component Mapping

Print the rule-to-component mapping for the specified [scanner](../GLOSSARY.md#scanner) and control.

```bash
finch get rule \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  --scanner "$SCANNER" \
  --rule "$RULE_ID"
```

To remove entries, see [Editing a Mappings File](editing-a-mappings-file.md).
