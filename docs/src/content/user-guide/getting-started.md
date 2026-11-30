# Getting Started

## Install Finch

Install Rust and Cargo. From the root of the Finch repository, run:

```bash
make build
finch --help
```

## Use the Command-Line Interface

The CLI demo adds a web application firewall [component](../GLOSSARY.md#component), associates it with an implemented [control](../GLOSSARY.md#control), and prints the entry as YAML.

![Finch CLI demo](assets/cli.gif)

## Use the Terminal Interface

Follow the [terminal interface walkthrough](creating-a-mappings-file.md) to export a [mappings file](../GLOSSARY.md#mappings-file) from an example [system security plan](../GLOSSARY.md#system-security-plan).

## Start the MCP Server

Run `finch start mcp` to start the Model Context Protocol (MCP) server.
Set your client's Streamable HTTP URL to `http://127.0.0.1:8765/mcp`.
To use a different port, run `finch start mcp --port 9000` and update the client URL.

Use `finch://schema/mappings` to read the JSON Schema for a [mappings file](../GLOSSARY.md#mappings-file).

The MCP demo starts the server on an available port, initializes a client over HTTP, and lists the available tools.

![Finch MCP server demo](assets/mcp.gif)
