# Viewing a Mappings File

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to view entries in a [mappings file](../GLOSSARY.md#mappings-file).

The `finch get` commands print JSON by default.
Use `-o yaml` or `--output-format yaml` to print YAML.
Use `--mappings-file PATH` to read a file other than `mappings.yaml`.

## View Components

To view all [components](../GLOSSARY.md#component) in file order, omit `--component-name`.
Each entry includes its implemented [controls](../GLOSSARY.md#control) and rule-to-component [mappings](../GLOSSARY.md#mapping).

```bash
finch get component
```

To view a single component, pass the `title` value from the output to `--component-name`.
Finch follows the OSCAL convention of storing the component name in `title`.

For example, if the output shows `"title": "Edge Gateway"`, use this command.

```bash
finch get component \
  --component-name "Edge Gateway"
```

## View a Control

To view a [control ID](../GLOSSARY.md#control-id) stored on a component, specify the component name and control ID.

```bash
finch get control \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID"
```

## View a Rule-to-Component Mapping

To view a rule-to-component mapping, specify the component name, control ID, [scanner](../GLOSSARY.md#scanner) name, and rule ID.

```bash
finch get rule \
  --component-name "$COMPONENT_NAME" \
  --control "$CONTROL_ID" \
  --scanner "$SCANNER" \
  --rule "$RULE_ID"
```

To remove entries, see [Editing a Mappings File](editing-a-mappings-file.md).
