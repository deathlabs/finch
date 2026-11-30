# Deleting Entries

A [component](../GLOSSARY.md#component) with implemented [controls](../GLOSSARY.md#control) cannot be deleted unless you pass `-f`. A control with dependent [mappings](../GLOSSARY.md#mapping) also requires `-f`. Finch lists the dependents when it rejects a deletion.

With `-f`, deleting a component also removes its controls and mappings. Deleting a control with `-f` removes the mappings that cite it on that component.

```bash
finch delete component --component-name "$COMPONENT_NAME" -f
finch delete control --component-name "$COMPONENT_NAME" --control "$CONTROL_ID" -f
finch delete rule --component-name "$COMPONENT_NAME" --control "$CONTROL_ID" --scanner "$SCANNER" --rule "$RULE_ID"
```
