use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::path::Path;

use chrono::{SecondsFormat, Utc};
use fluent_uri::UriRef;
use regex::Regex;
use serde::Deserialize;
use serde_json::{Value, json};
use tempfile::NamedTempFile;
use uuid::Uuid;

use crate::error::Error;
use crate::ops;

const OSCAL_VERSION: &str = "1.1.3";

#[derive(Clone, Debug, Deserialize)]
struct PlanDocument {
    #[serde(rename = "system-security-plan")]
    plan: Plan,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Plan {
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub metadata: PlanMetadata,
    #[serde(default)]
    control_implementation: ControlImplementation,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PlanMetadata {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub last_modified: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct ControlImplementation {
    #[serde(default)]
    implemented_requirements: Vec<Requirement>,
}

#[derive(Clone, Debug, Deserialize)]
struct Requirement {
    #[serde(rename = "control-id")]
    control_id: String,
}

impl Plan {
    pub fn controls(&self) -> Vec<String> {
        let mut controls: Vec<String> = self
            .control_implementation
            .implemented_requirements
            .iter()
            .map(|requirement| requirement.control_id.clone())
            .collect();
        controls.sort();
        controls.dedup();
        controls
    }
}

pub fn load(path: &Path) -> Result<Plan, Error> {
    let file: File = File::open(path)?;
    let document: PlanDocument = serde_json::from_reader(BufReader::new(file))?;
    Ok(document.plan)
}

/// Generate a draft OSCAL SSP from the supplied system details and control IDs.
pub fn generate(
    system_name: &str,
    description: &str,
    profile: &str,
    controls: &[String],
    output: &Path,
) -> Result<(), Error> {
    let system_name: &str = ops::non_empty(system_name, "system name")?;
    if system_name.chars().any(char::is_control) {
        return Err(Error::Invalid(
            "expected a single-line system name".to_owned(),
        ));
    }
    let description: &str = ops::non_empty(description, "system description")?;
    let profile: &str = ops::non_empty(profile, "profile URI reference")?;
    if profile.starts_with('#') || UriRef::parse(profile).is_err() {
        return Err(Error::Invalid(
            "expected an absolute URI or relative URI to a profile".to_owned(),
        ));
    }
    if controls.is_empty() {
        return Err(Error::Invalid(
            "expected at least one control ID".to_owned(),
        ));
    }
    let token: Regex =
        Regex::new(r"^[\p{L}_][\p{L}\p{N}._-]*$").expect("valid OSCAL token pattern");
    let mut control_ids: BTreeSet<&str> = BTreeSet::new();
    for control in controls {
        let control: &str = control.trim();
        if !token.is_match(control) {
            return Err(Error::Invalid(format!(
                "expected an OSCAL control ID, got {control:?}"
            )));
        }
        control_ids.insert(control);
    }

    let component_uuid: Uuid = Uuid::new_v4();
    let requirements: Vec<Value> = control_ids
        .into_iter()
        .map(|control_id| {
            json!({
                "uuid": Uuid::new_v4().to_string(),
                "control-id": control_id,
                "by-components": [{
                    "uuid": Uuid::new_v4().to_string(),
                    "component-uuid": component_uuid.to_string(),
                    "description": "Implementation details are to be supplied."
                }]
            })
        })
        .collect();
    let document: Value = json!({
        "system-security-plan": {
            "uuid": Uuid::new_v4().to_string(),
            "metadata": {
                "title": format!("{system_name} SSP"),
                "last-modified": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                "version": "0.1.0",
                "oscal-version": OSCAL_VERSION
            },
            "import-profile": {"href": profile},
            "system-characteristics": {
                "system-ids": [{"id": Uuid::new_v4().to_string()}],
                "system-name": system_name,
                "description": description,
                "system-information": {
                    "information-types": [{
                        "title": "Example system information",
                        "description": "Identify the information types before using this plan."
                    }]
                },
                "status": {"state": "under-development"},
                "authorization-boundary": {
                    "description": "Define the system boundary before using this plan."
                }
            },
            "system-implementation": {
                "users": [{
                    "uuid": Uuid::new_v4().to_string(),
                    "title": "Example user"
                }],
                "components": [{
                    "uuid": component_uuid.to_string(),
                    "type": "this-system",
                    "title": system_name,
                    "description": description,
                    "status": {"state": "under-development"}
                }]
            },
            "control-implementation": {
                "description": "Draft control implementation.",
                "implemented-requirements": requirements
            }
        }
    });

    let parent: &Path = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut file: NamedTempFile = NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut file, &document).map_err(io::Error::from)?;
    writeln!(file)?;
    file.persist_noclobber(output).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            Error::AlreadyExists(format!(
                "expected a new output file at {}",
                output.display()
            ))
        } else {
            Error::Io(error.error)
        }
    })?;
    Ok(())
}
