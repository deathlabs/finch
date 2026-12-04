# Viewing Components

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to view [components](../GLOSSARY.md#component) in a [mappings file](../GLOSSARY.md#mappings-file).

The `finch get` commands print JSON by default.
Use `-o yaml` or `--output-format yaml` to print YAML.
Use `--mappings-file PATH` to read a file other than `mappings.yaml`.

To view all components in file order, omit `--component-name`.
Each entry includes its implemented [controls](../GLOSSARY.md#control) and rule-to-component [mappings](../GLOSSARY.md#mapping).

```bash
finch get component
```

To view a single component, pass the `title` value from the output to `--component-name`.
Finch follows the OSCAL convention of storing the component name in `title`.

For example, if the output shows `"title": "WAF"`, use this command.

```bash
finch get component --component-name "WAF"
```

For individual entries, see how to [view controls and rule-to-component mappings](proposing-a-new-control-to-component-mapping.md#view-controls).
To remove entries, see [Editing a Mappings File](editing-a-mappings-file.md).
