use std::collections::BTreeMap;

use chrono::{NaiveDate, SecondsFormat, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer};

use crate::catalog::Scanner;
use crate::error::Error;
use crate::ssp::Plan;

/// An OSCAL-based representation of a [hosting platform](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#hosting-platform) element and the implemented [controls](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) it supports.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, JsonSchema)]
#[serde(try_from = "ComponentDocument")]
#[schemars(with = "ComponentDocument")]
pub struct Component {
    /// Unique ID for the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    pub uuid: String,
    /// Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    pub title: String,
    /// Type of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    pub component_type: String,
    /// Description of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    pub description: String,
    /// Purpose of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    pub purpose: String,
    /// Control-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) represented by IDs of implemented [controls](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control).
    pub controls: Vec<String>,
    /// Rule-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) grouped by [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).
    pub rules: Vec<ScannerRules>,
}

/// An OSCAL-based representation of a [hosting platform](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#hosting-platform) element and the implemented [controls](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) it supports.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Component")]
struct ComponentDocument {
    /// Unique ID for the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    uuid: String,
    /// Name of the component.
    title: String,
    /// Type of the component.
    #[serde(rename = "type")]
    component_type: String,
    /// Description of the component.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    description: String,
    /// Purpose of the component.
    purpose: String,
    /// Implemented controls and the rules each control mitigates.
    #[schemars(required, with = "Vec<ImplementedControl>")]
    controls: Option<Vec<ImplementedControl>>,
    #[serde(rename = "controls_implemented_by_this_component", skip_serializing)]
    #[schemars(skip)]
    legacy_controls: Option<Vec<LegacyControlEntry>>,
    #[serde(
        rename = "security_rules_mitigated_by_this_component",
        default,
        skip_serializing
    )]
    #[schemars(skip)]
    legacy_rules: Vec<ScannerRules>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LegacyControlEntry {
    Grouped(ScannerGroupedControl),
    Id(String),
}

#[derive(Deserialize)]
struct ScannerGroupedControl {
    id: String,
    #[serde(flatten)]
    scanners: BTreeMap<String, Vec<LegacyMitigatedRule>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyMitigatedRule {
    id: String,
    justification: String,
    expiry: String,
}

/// An implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) and the rules it mitigates.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ImplementedControl {
    /// ID of the implemented control.
    id: String,
    /// Rules whose risk the control mitigates on this component.
    mitigates: Vec<MitigatedRule>,
}

/// A scanner rule mitigated by the containing control.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MitigatedRule {
    /// Name of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner), such as `zap`.
    scanner: String,
    /// ID of the scanner rule.
    id: String,
    /// [Justification](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#justification) for how the control mitigates the rule's risk.
    justification: String,
    /// [Expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry) as a valid calendar date in YYYY-MM-DD format.
    #[schemars(extend("format" = "date"))]
    expiry: String,
}

impl From<LegacyControlEntry> for ImplementedControl {
    fn from(control: LegacyControlEntry) -> Self {
        match control {
            LegacyControlEntry::Id(id) => Self {
                id,
                mitigates: Vec::new(),
            },
            LegacyControlEntry::Grouped(control) => Self {
                id: control.id,
                mitigates: control
                    .scanners
                    .into_iter()
                    .flat_map(|(scanner, rules)| {
                        rules.into_iter().map(move |rule| MitigatedRule {
                            scanner: scanner.clone(),
                            id: rule.id,
                            justification: rule.justification,
                            expiry: rule.expiry,
                        })
                    })
                    .collect(),
            },
        }
    }
}

impl TryFrom<ComponentDocument> for Component {
    type Error = String;

    fn try_from(document: ComponentDocument) -> Result<Self, Self::Error> {
        let controls: Vec<ImplementedControl> = match (document.controls, document.legacy_controls)
        {
            (Some(controls), None) if document.legacy_rules.is_empty() => controls,
            (None, Some(controls))
                if document.legacy_rules.is_empty()
                    || controls
                        .iter()
                        .all(|control| matches!(control, LegacyControlEntry::Id(_))) =>
            {
                controls.into_iter().map(ImplementedControl::from).collect()
            }
            (None, None) => return Err("missing field `controls`".to_owned()),
            _ => {
                return Err(format!(
                    "expected either legacy or current controls on {:?}",
                    document.title
                ));
            }
        };
        let mut component: Component = Self {
            uuid: document.uuid,
            title: document.title,
            component_type: document.component_type,
            description: document.description,
            purpose: document.purpose,
            controls: Vec::with_capacity(controls.len()),
            rules: document.legacy_rules,
        };
        for ImplementedControl { id, mitigates } in controls {
            if component.controls.contains(&id) {
                return Err(format!(
                    "expected unique control IDs on {:?}, found {id:?} twice",
                    component.title
                ));
            }
            for rule in mitigates {
                let tool: String = Scanner::find(&rule.scanner)
                    .map_or(rule.scanner, |scanner| scanner.name().to_owned());
                let mapping: RuleToComponentMapping = RuleToComponentMapping {
                    id: rule.id,
                    control: id.clone(),
                    justification: rule.justification,
                    expiry: rule.expiry,
                };
                if let Some(group) = component.rules.iter_mut().find(|group| group.tool == tool) {
                    group.rules.push(mapping);
                } else {
                    component.rules.push(ScannerRules {
                        tool,
                        rules: vec![mapping],
                    });
                }
            }
            component.controls.push(id);
        }
        for rule in component.rules.iter().flat_map(|group| &group.rules) {
            rule.checked_expiry()?;
        }
        Ok(component)
    }
}

impl Serialize for Component {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut controls: Vec<ImplementedControl> = self
            .controls
            .iter()
            .map(|id| ImplementedControl {
                id: id.clone(),
                mitigates: Vec::new(),
            })
            .collect();
        for group in &self.rules {
            let scanner: String = group.tool.to_ascii_lowercase();
            for rule in &group.rules {
                let control = controls
                    .iter_mut()
                    .find(|control| control.id == rule.control)
                    .ok_or_else(|| {
                        serde::ser::Error::custom(format!(
                            "expected control {:?} on {:?} for rule {:?}",
                            rule.control, self.title, rule.id
                        ))
                    })?;
                control.mitigates.push(MitigatedRule {
                    scanner: scanner.clone(),
                    id: rule.id.clone(),
                    justification: rule.justification.clone(),
                    expiry: rule
                        .checked_expiry()
                        .map_err(serde::ser::Error::custom)?
                        .format("%Y-%m-%d")
                        .to_string(),
                });
            }
        }
        for control in &mut controls {
            control
                .mitigates
                .sort_by(|left, right| left.scanner.cmp(&right.scanner));
        }
        ComponentDocument {
            uuid: self.uuid.clone(),
            title: self.title.clone(),
            component_type: self.component_type.clone(),
            description: self.description.clone(),
            purpose: self.purpose.clone(),
            controls: Some(controls),
            legacy_controls: None,
            legacy_rules: Vec::new(),
        }
        .serialize(serializer)
    }
}

/// Rule-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) for one [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScannerRules {
    /// Name of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).
    pub tool: String,
    /// Rule-to-component [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) for this [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).
    pub rules: Vec<RuleToComponentMapping>,
}

/// A [mappings file](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mappings-file) records [mappings](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingsFile {
    /// Details about the source [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan) and file generation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<MappingsMetadata>,
    /// [Components](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component) recorded in the file.
    pub components: Vec<Component>,
}

/// Details about the source [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan) and file generation.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingsMetadata {
    /// Unique ID of the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system_security_plan_uuid: String,
    /// Title of the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system_security_plan_title: String,
    /// Version of the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system_security_plan_version: String,
    /// When the [system security plan](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#system-security-plan) was last modified.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system_security_plan_last_modified: String,
    /// When Finch generated the [mappings file](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mappings-file).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub generated_at: String,
}

impl MappingsFile {
    pub fn from_plan(plan: &Plan, components: Vec<Component>) -> Self {
        Self {
            metadata: Some(MappingsMetadata {
                system_security_plan_uuid: plan.uuid.clone(),
                system_security_plan_title: plan.metadata.title.clone(),
                system_security_plan_version: plan.metadata.version.clone(),
                system_security_plan_last_modified: plan.metadata.last_modified.clone(),
                generated_at: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
            }),
            components,
        }
    }
}

/// A rule-to-component [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) relates a [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule to the containing [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component). It identifies the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) that supports the mapping.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleToComponentMapping {
    /// ID of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule.
    pub id: String,
    /// ID of the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) that supports this [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).
    pub control: String,
    /// [Justification](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#justification) for how the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) mitigates the [risk](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#risk) associated with the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule.
    pub justification: String,
    /// [Expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry) in YYYY-MM-DD format. This is the last date on which the [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) is valid.
    pub expiry: String,
}

impl RuleToComponentMapping {
    fn checked_expiry(&self) -> Result<NaiveDate, String> {
        validate_expiry(&self.expiry).map_err(|error| {
            format!(
                "rule {:?} for control {:?} has expiry {:?}: {error}",
                self.id, self.control, self.expiry
            )
        })
    }
}

pub fn validate_expiry(expiry: &str) -> Result<NaiveDate, Error> {
    let expiry: &str = expiry.trim();
    let invalid = || Error::Invalid("expected a valid expiry date in YYYY-MM-DD format".to_owned());
    let date: NaiveDate = NaiveDate::parse_from_str(expiry, "%Y-%m-%d").map_err(|_| invalid())?;
    if expiry.len() != 10
        || date.format("%Y-%m-%d").to_string() != expiry
        || expiry.starts_with("0000")
    {
        return Err(invalid());
    }
    Ok(date)
}

#[deprecated(since = "0.1.1", note = "use RuleToComponentMapping")]
pub use RuleToComponentMapping as RuleMapping;

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT: &str = r#"
metadata:
  generated_at: "2026-11-26T00:00:00Z"
components:
- uuid: c1fa4af7-c3bf-4748-b88f-cf74569e1cac
  title: Gateway
  type: service
  description: Example gateway
  purpose: Filter requests
  controls_implemented_by_this_component: [sc-7, si-4]
  security_rules_mitigated_by_this_component:
  - tool: ZAP
    rules:
    - id: "10038"
      control: sc-7
      justification: Example justification
      expiry: "2028-02-29"
"#;

    #[test]
    fn round_trips_mappings() {
        let document: MappingsFile = serde_yaml_ng::from_str(DOCUMENT).unwrap();
        let yaml: String = serde_yaml_ng::to_string(&document).unwrap();
        let restored: MappingsFile = serde_yaml_ng::from_str(&yaml).unwrap();
        assert_eq!(restored, document);
        assert_eq!(restored.components[0].rules[0].rules[0].id, "10038");
        let json: serde_json::Value = serde_json::to_value(&restored).unwrap();
        let component: &serde_json::Value = &json["components"][0];
        assert!(
            component
                .get("security_rules_mitigated_by_this_component")
                .is_none()
        );
        assert!(
            component
                .get("controls_implemented_by_this_component")
                .is_none()
        );
        assert_eq!(
            component["controls"],
            serde_json::json!([
                {"id": "sc-7", "mitigates": [{"scanner": "zap", "id": "10038", "justification": "Example justification", "expiry": "2028-02-29"}]},
                {"id": "si-4", "mitigates": []},
            ])
        );

        let mut grouped: serde_json::Value = json.clone();
        let component = grouped["components"][0].as_object_mut().unwrap();
        component.remove("controls");
        component.insert("controls_implemented_by_this_component".to_owned(), serde_json::json!([
            {"id": "sc-7", "ZAP": [{"id": "10038", "justification": "Example justification", "expiry": "2028-02-29"}]},
            {"id": "si-4"},
        ]));
        let loaded: MappingsFile = serde_json::from_value(grouped.clone()).unwrap();
        assert_eq!(loaded, document);

        let grouped: String = serde_yaml_ng::to_string(&grouped).unwrap();
        for layout in [DOCUMENT, yaml.as_str(), grouped.as_str()] {
            for date in ["6666-16-99", "2027-02-29", "2028-04-31"] {
                let invalid: String = layout.replace("2028-02-29", date);
                let result: Result<MappingsFile, serde_yaml_ng::Error> =
                    serde_yaml_ng::from_str(&invalid);
                let message: String = result.unwrap_err().to_string();
                assert!(message.contains(date), "{message}");
                assert!(
                    message.contains("expected a valid expiry date"),
                    "{message}"
                );
            }
        }

        let mut invalid: MappingsFile = document;
        invalid.components[0].rules[0].rules[0].expiry = "6666-16-99".to_owned();
        let error = serde_yaml_ng::to_string(&invalid).unwrap_err();
        assert!(error.to_string().contains("expected a valid expiry date"));
    }

    #[test]
    fn rejects_unknown_fields_at_every_level() {
        for (line, extra) in [
            ("components:", "typo: true\n"),
            ("  generated_at:", "  typo: true\n"),
            ("  title:", "  typo: true\n"),
            ("    rules:", "    typo: true\n"),
            ("      expiry:", "      typo: true\n"),
        ] {
            let yaml: String = DOCUMENT.replace(line, &format!("{extra}{line}"));
            let result: Result<MappingsFile, serde_yaml_ng::Error> = serde_yaml_ng::from_str(&yaml);
            assert!(result.unwrap_err().to_string().contains("unknown field"));
        }
    }

    #[test]
    fn rejects_bare_rules_and_missing_fields() {
        let yaml: String = DOCUMENT.replace(
            "    - id: \"10038\"\n      control: sc-7\n      justification: Example justification\n      expiry: \"2028-02-29\"",
            "    - \"10038\"",
        );
        let result: Result<MappingsFile, serde_yaml_ng::Error> = serde_yaml_ng::from_str(&yaml);
        assert!(result.is_err());
        for field in ["id", "control", "justification", "expiry"] {
            let rule = DOCUMENT.split_once("    - id:").unwrap().1;
            let missing: String = format!("id:{rule}")
                .lines()
                .filter(|line| !line.trim_start().starts_with(&format!("{field}:")))
                .map(str::trim_start)
                .collect::<Vec<_>>()
                .join("\n");
            let result: Result<RuleToComponentMapping, serde_yaml_ng::Error> =
                serde_yaml_ng::from_str(&missing);
            assert!(result.unwrap_err().to_string().contains("missing field"));
        }
    }
}
