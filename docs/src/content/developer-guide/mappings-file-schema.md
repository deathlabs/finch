# Mappings File Schema

This guide explains how to format rule entries in a [mappings file](../GLOSSARY.md#mappings-file).
Each rule entry must be an object with an `id`, [`control`](../GLOSSARY.md#control), [`justification`](../GLOSSARY.md#justification), and [`expiry`](../GLOSSARY.md#expiry).
Finch rejects unrecognized keys. See [the example](https://github.com/deathlabs/finch/blob/main/mappings.yaml).

The `add` command reports an error if the entry already exists. The `--mappings-file` option defaults to `mappings.yaml`.
