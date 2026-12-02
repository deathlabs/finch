# MappingsFile

A [mappings file](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mappings-file) records [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).

### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| components | `array` | ✅ | [Component](#component) | [Components](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component) recorded in the file. |
| metadata | `object` or `null` |  | [MappingsMetadata](#mappingsmetadata) | Details about the source [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan) and file generation. |


---

# Definitions

## Component

An OSCAL-based representation of a [hosting platform](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#hosting-platform) element and the implemented [controls](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) it supports.

#### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| controls_implemented_by_this_component | `array` | ✅ | string | Control-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) represented by IDs of implemented [controls](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control). |
| purpose | `string` | ✅ | string | Purpose of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). |
| security_rules_mitigated_by_this_component | `array` | ✅ | [ScannerRules](#scannerrules) | Rule-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) grouped by [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner). |
| title | `string` | ✅ | string | Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). |
| type | `string` | ✅ | string | Type of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). |
| uuid | `string` | ✅ | string | Unique ID for the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). |
| description | `string` |  | string | Description of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). |

## MappingsMetadata

Details about the source [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan) and file generation.

#### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| generated_at | `string` |  | string | When Finch generated the [mappings file](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mappings-file). |
| system_security_plan_last_modified | `string` |  | string | When the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan) was last modified. |
| system_security_plan_title | `string` |  | string | Title of the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan). |
| system_security_plan_uuid | `string` |  | string | Unique ID of the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan). |
| system_security_plan_version | `string` |  | string | Version of the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan). |

## RuleToComponentMapping

A rule-to-component [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) relates a [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule to the containing [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). It identifies the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) that supports the mapping.

#### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| control | `string` | ✅ | string | ID of the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) that supports this [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping). |
| expiry | `string` | ✅ | string | [Expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry) in YYYY-MM-DD format. This is the last date on which the [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) is valid. |
| id | `string` | ✅ | string | ID of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule. |
| justification | `string` | ✅ | string | [Justification](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#justification) for how the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) mitigates the [risk](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#risk) associated with the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule. |

## ScannerRules

Rule-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) for one [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).

#### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| rules | `array` | ✅ | [RuleToComponentMapping](#ruletocomponentmapping) | Rule-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) for this [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner). |
| tool | `string` | ✅ | string | Name of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner). |


---

Markdown generated with [jsonschema-markdown](https://github.com/elisiariocouto/jsonschema-markdown).
