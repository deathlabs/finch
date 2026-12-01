# Viewing and Deleting Entries in a Mappings File

Use this guide to check what’s in your [mappings file](../GLOSSARY.md#mappings-file) and remove entries you no longer need.
The examples show when deleting one entry also removes others.

## View Entries

The `finch get` commands print JSON by default.
Use `-o yaml` or `--output-format yaml` to print YAML.
Use `--mappings-file PATH` to read a [mappings file](../GLOSSARY.md#mappings-file) other than `mappings.yaml`.

### View a Component

Print a [component](../GLOSSARY.md#component) with its implemented [controls](../GLOSSARY.md#control) and rule [mappings](../GLOSSARY.md#mapping).

```bash
finch get component --component-name "$COMPONENT_NAME"
```

### View a Control

Print the stored ID of an implemented [control](../GLOSSARY.md#control).

```bash
finch get control --component-name "$COMPONENT_NAME" --control "$CONTROL_ID"
```

### View a Rule Mapping

Print the rule [mapping](../GLOSSARY.md#mapping) for the specified [scanner](../GLOSSARY.md#scanner) and [control](../GLOSSARY.md#control).

```bash
finch get rule --component-name "$COMPONENT_NAME" --control "$CONTROL_ID" --scanner "$SCANNER" --rule "$RULE_ID"
```

## Delete Entries

If you omit `-f` when Finch requires it, Finch rejects the deletion and lists the dependent entries.

### Delete a Component

To delete a [component](../GLOSSARY.md#component) with implemented [controls](../GLOSSARY.md#control), use `-f`.
This option also deletes all [controls](../GLOSSARY.md#control) and [mappings](../GLOSSARY.md#mapping) for that [component](../GLOSSARY.md#component).

```bash
finch delete component --component-name "$COMPONENT_NAME" -f
```

### Delete a Control

To delete a [control](../GLOSSARY.md#control) with dependent [mappings](../GLOSSARY.md#mapping), use `-f`.
This option also deletes the [mappings](../GLOSSARY.md#mapping) that cite the [control](../GLOSSARY.md#control) on the specified [component](../GLOSSARY.md#component).

```bash
finch delete control --component-name "$COMPONENT_NAME" --control "$CONTROL_ID" -f
```

### Delete a Rule Mapping

To delete a rule [mapping](../GLOSSARY.md#mapping), specify the [component](../GLOSSARY.md#component), [control](../GLOSSARY.md#control), [scanner](../GLOSSARY.md#scanner), and rule ID.

```bash
finch delete rule --component-name "$COMPONENT_NAME" --control "$CONTROL_ID" --scanner "$SCANNER" --rule "$RULE_ID"
```
