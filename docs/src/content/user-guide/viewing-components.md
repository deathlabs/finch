# Viewing Components

This guide explains how [tenants](../GLOSSARY.md#tenant) or [security teams](../GLOSSARY.md#security-team) can use Finch to view [components](../GLOSSARY.md#component) in a [mappings file](../GLOSSARY.md#mappings-file).

## Using the CLI

The `finch get` commands print JSON by default.
Use `-o yaml` or `--output-format yaml` to print YAML.
Use `--mappings-file PATH` to read a file other than `mappings.yaml`.

To view all components in file order, omit `--component-name`.
Each entry lists its implemented [controls](../GLOSSARY.md#control). Each control lists the rule-to-component [mappings](../GLOSSARY.md#mapping) it supports in `mitigates`. Each rule names its [scanner](../GLOSSARY.md#scanner).

```bash
finch get component
```

To view a single component, pass the `title` value from the output to `--component-name`.
Finch follows the OSCAL convention of storing the component name in `title`.

For example, if the output shows `"title": "WAF"`, use this command.

```bash
finch get component --component-name "WAF"
```

The WAF example below has one ZAP rule mapping under `sc-7` and a second control with no rule mappings.

```yaml
controls:
  - id: sc-7
    mitigates:
      - scanner: zap
        id: "10020"
        justification: The WAF sets the anti-clickjacking response header.
        expiry: "2027-11-25"
  - id: si-4
    mitigates: []
```

Finch reads earlier mappings file formats. Saving a change writes the `controls` and `mitigates` format.

For individual entries, see how to [view controls and rule-to-component mappings](proposing-a-new-control-to-component-mapping.md#view-controls).

## Using the MCP Server

Start the [MCP server](../GLOSSARY.md#mcp-server) with the path to the file you want to inspect.

```bash
finch start mcp --mappings-file mappings.yaml
```

In a client that supports [MCP](../GLOSSARY.md#mcp) over Streamable HTTP, add a server named `finch` with the URL `http://127.0.0.1:8765/mcp`.
Ask the client to call `get_component` with the component name. For example, if your file contains `WAF`, use this prompt.

> Use Finch's `get_component` tool to show the `WAF` component.

Finch returns the component with its implemented controls and rule-to-component mappings. To view individual entries, use `get_control` or `get_rule`.

To remove entries, see [Editing a Mappings File](editing-a-mappings-file.md).
