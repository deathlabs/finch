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
| controls | `array` | ✅ | [ImplementedControl](#implementedcontrol) | Implemented controls and the rules each control mitigates. |
| purpose | `string` | ✅ | string | Purpose of the component. |
| title | `string` | ✅ | string | Name of the component. |
| type | `string` | ✅ | string | Type of the component. |
| uuid | `string` | ✅ | string | Unique ID for the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). |
| description | `string` |  | string | Description of the component. |

## ImplementedControl

An implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) and the rules it mitigates.

#### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| id | `string` | ✅ | string | ID of the implemented control. |
| mitigates | `array` | ✅ | [MitigatedRule](#mitigatedrule) | Rules whose risk the control mitigates on this component. |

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

## MitigatedRule

A scanner rule mitigated by the containing control.

#### Type: `object`

> ⚠️ Additional properties are not allowed.

| Property | Type | Required | Possible values | Description |
| -------- | ---- | -------- | --------------- | ----------- |
| expiry | `string` | ✅ | Format: [`date`](https://json-schema.org/understanding-json-schema/reference/string#built-in-formats) | [Expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry) as a valid calendar date in YYYY-MM-DD format. |
| id | `string` | ✅ | string | ID of the scanner rule. |
| justification | `string` | ✅ | string | [Justification](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#justification) for how the control mitigates the rule's risk. |
| scanner | `string` | ✅ | string | Name of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner), such as `zap`. |


---

Markdown generated with [jsonschema-markdown](https://github.com/elisiariocouto/jsonschema-markdown).
