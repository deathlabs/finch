use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use chrono::{SecondsFormat, Utc};
use clap::{Args, ValueEnum};
use fluent_uri::UriRef;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::NamedTempFile;
use uuid::{Uuid, Variant};

use crate::error::Error;
use crate::ops;
use crate::output::OutputFormat;

const OSCAL_VERSION: &str = "1.1.3";

/// Input for creating an OSCAL System Security Plan.
#[derive(Args, Debug)]
pub struct CreatePlan {
    #[arg(long, help = "Title of the SSP")]
    pub title: String,
    #[arg(long, help = "Version of the SSP document")]
    pub version: String,
    #[arg(long, help = "Use this UUID for the SSP")]
    pub ssp_uuid: Option<String>,
    #[arg(
        long,
        value_name = "URI",
        help = "Profile URI reference, relative to the output SSP if local"
    )]
    pub profile: String,
    #[arg(long, help = "Identifier assigned to the system")]
    pub system_id: String,
    #[arg(long, help = "Name of the system")]
    pub system_name: String,
    #[arg(long, help = "Description of the system")]
    pub description: String,
    #[arg(long, value_enum, help = "Operational status of the system")]
    pub system_status: SystemStatus,
    #[arg(long, help = "Describe the system status (required for other)")]
    pub system_status_remarks: Option<String>,
    #[arg(long, help = "Description of the authorization boundary")]
    pub authorization_boundary: String,
    #[arg(long, help = "Title of an information type used by the system")]
    pub information_type_title: String,
    #[arg(long, help = "Description of the information type")]
    pub information_type_description: String,
    #[arg(long, help = "Title of the component")]
    pub component_title: String,
    #[arg(
        long,
        help = "Standard OSCAL or locally defined component type",
        long_help = "Component type. OSCAL defines this-system, system, interconnection, software, hardware, service, policy, physical, process-procedure, plan, guidance, standard, validation, and network. Locally defined types are also accepted."
    )]
    pub component_type: String,
    #[arg(long, help = "Description of the component")]
    pub component_description: String,
    #[arg(long, value_enum, help = "Operational status of the component")]
    pub component_status: ComponentStatus,
    #[arg(long, help = "Use this UUID for the component")]
    pub component_uuid: Option<String>,
    #[arg(long, help = "Describe the approach to implementing controls")]
    pub control_implementation_description: String,
    #[arg(
        long = "control",
        value_name = "ID[=UUID]",
        required = true,
        help = "Implemented control ID with an optional UUID (repeatable)"
    )]
    pub controls: Vec<String>,
}

/// The operating states defined by OSCAL for a system.
#[derive(Clone, Copy, Debug, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum SystemStatus {
    Operational,
    UnderDevelopment,
    UnderMajorModification,
    Disposition,
    Other,
}

/// The operating states defined by OSCAL for a component.
#[derive(Clone, Copy, Debug, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum ComponentStatus {
    Operational,
    UnderDevelopment,
    Disposition,
    Other,
}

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
    let (plan, _): (Plan, OutputFormat) = parse_plan(&fs::read_to_string(path)?)?;
    Ok(plan)
}

/// Read the complete document after checking that Finch can load the plan.
pub fn read_document(path: &Path) -> Result<String, Error> {
    let (document, _): (String, OutputFormat) = read_document_with_format(path)?;
    Ok(document)
}

pub(crate) fn read_document_with_format(path: &Path) -> Result<(String, OutputFormat), Error> {
    let document: String = fs::read_to_string(path)?;
    let (_, format): (Plan, OutputFormat) = parse_plan(&document)?;
    Ok((document, format))
}

fn parse_plan(document: &str) -> Result<(Plan, OutputFormat), Error> {
    match serde_json::from_str(document) {
        Ok(PlanDocument { plan }) => Ok((plan, OutputFormat::Json)),
        Err(json_error) => match serde_yaml_ng::from_str(document) {
            Ok(PlanDocument { plan }) => Ok((plan, OutputFormat::Yaml)),
            Err(_) if document.trim_start().starts_with('{') => Err(json_error.into()),
            Err(error) => Err(Error::Invalid(format!(
                "expected an OSCAL System Security Plan: {error}"
            ))),
        },
    }
}

/// Generate a draft OSCAL SSP from the supplied details.
pub fn generate(input: &CreatePlan, output: &Path) -> Result<(), Error> {
    generate_with_format(input, output, OutputFormat::Json)
}

pub(crate) fn generate_with_format(
    input: &CreatePlan,
    output: &Path,
    output_format: OutputFormat,
) -> Result<(), Error> {
    let system_name: &str = single_line(&input.system_name, "system name")?;
    if system_name.chars().any(char::is_control) {
        return Err(Error::Invalid(
            "expected a single-line system name".to_owned(),
        ));
    }
    let profile: &str = ops::non_empty(&input.profile, "profile URI reference")?;
    if profile.starts_with('#') || UriRef::parse(profile).is_err() {
        return Err(Error::Invalid(
            "expected an absolute URI or relative URI to a profile".to_owned(),
        ));
    }
    let mut system_status: Value = json!({"state": input.system_status});
    match &input.system_status_remarks {
        Some(remarks) => {
            system_status["remarks"] = json!(ops::non_empty(remarks, "system status remarks")?);
        }
        None if matches!(input.system_status, SystemStatus::Other) => {
            return Err(Error::Invalid(
                "expected --system-status-remarks when --system-status is other".to_owned(),
            ));
        }
        None => {}
    }

    let ssp_uuid: Uuid = input
        .ssp_uuid
        .as_deref()
        .map(|value| parse_uuid(value, "SSP"))
        .transpose()?
        .unwrap_or_else(Uuid::new_v4);
    let component_uuid: Uuid = input
        .component_uuid
        .as_deref()
        .map(|value| parse_uuid(value, "component"))
        .transpose()?
        .unwrap_or_else(Uuid::new_v4);
    let user_uuid: Uuid = Uuid::new_v4();
    let mut used_uuids: BTreeSet<Uuid> = BTreeSet::from([ssp_uuid, component_uuid, user_uuid]);
    if used_uuids.len() != 3 {
        return Err(Error::Invalid(
            "expected distinct UUIDs for the SSP, component, and user".to_owned(),
        ));
    }
    let requirements: Vec<Value> = control_requirements(&input.controls, &mut used_uuids)?;
    let document: Value = json!({
        "system-security-plan": {
            "uuid": ssp_uuid.to_string(),
            "metadata": {
                "title": single_line(&input.title, "SSP title")?,
                "last-modified": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                "version": single_line(&input.version, "SSP version")?,
                "oscal-version": OSCAL_VERSION
            },
            "import-profile": {"href": profile},
            "system-characteristics": {
                "system-ids": [{"id": single_line(&input.system_id, "system ID")?}],
                "system-name": system_name,
                "description": ops::non_empty(&input.description, "system description")?,
                "system-information": {
                    "information-types": [{
                        "title": single_line(&input.information_type_title, "information type title")?,
                        "description": ops::non_empty(&input.information_type_description, "information type description")?
                    }]
                },
                "status": system_status,
                "authorization-boundary": {
                    "description": ops::non_empty(&input.authorization_boundary, "authorization boundary description")?
                }
            },
            "system-implementation": {
                "users": [{"uuid": user_uuid.to_string()}],
                "components": [{
                    "uuid": component_uuid.to_string(),
                    "type": single_line(&input.component_type, "component type")?,
                    "title": single_line(&input.component_title, "component title")?,
                    "description": ops::non_empty(&input.component_description, "component description")?,
                    "status": {"state": input.component_status}
                }]
            },
            "control-implementation": {
                "description": ops::non_empty(&input.control_implementation_description, "control implementation description")?,
                "implemented-requirements": requirements
            }
        }
    });

    let parent: &Path = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut file: NamedTempFile = NamedTempFile::new_in(parent)?;
    output_format.write(&mut file, &document)?;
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

fn single_line<'a>(value: &'a str, field: &str) -> Result<&'a str, Error> {
    let value: &str = ops::non_empty(value, field)?;
    if value.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return Err(Error::Invalid(format!("expected a single-line {field}")));
    }
    Ok(value)
}

fn parse_uuid(value: &str, field: &str) -> Result<Uuid, Error> {
    let uuid: Result<Uuid, uuid::Error> = value.parse();
    if let Ok(uuid) = uuid
        && matches!(uuid.get_version_num(), 4 | 5)
        && uuid.get_variant() == Variant::RFC4122
    {
        return Ok(uuid);
    }
    Err(Error::Invalid(format!(
        "expected an OSCAL UUID (version 4 or 5) for {field}, got {value:?}"
    )))
}

fn control_requirements(
    controls: &[String],
    used_uuids: &mut BTreeSet<Uuid>,
) -> Result<Vec<Value>, Error> {
    if controls.is_empty() {
        return Err(Error::Invalid(
            "expected at least one control ID".to_owned(),
        ));
    }
    let token: Regex =
        Regex::new(r"^[\p{L}_][\p{L}\p{N}._-]*$").expect("valid OSCAL token pattern");
    let mut uuids_by_control: BTreeMap<&str, Option<Uuid>> = BTreeMap::new();
    for control in controls {
        let control: &str = control.trim();
        let (control_id, supplied_uuid): (&str, Option<&str>) = control
            .split_once('=')
            .map_or((control, None), |(id, uuid)| (id, Some(uuid)));
        if !token.is_match(control_id) {
            return Err(Error::Invalid(format!(
                "expected an OSCAL control ID, got {control_id:?}"
            )));
        }
        let existing_uuid: &mut Option<Uuid> = uuids_by_control.entry(control_id).or_default();
        if let Some(supplied_uuid) = supplied_uuid {
            let uuid: Uuid = parse_uuid(supplied_uuid, &format!("control {control_id}"))?;
            if existing_uuid.is_some_and(|existing| existing != uuid) {
                return Err(Error::Invalid(format!(
                    "expected one UUID for control {control_id}"
                )));
            }
            *existing_uuid = Some(uuid);
        }
    }

    uuids_by_control
        .into_iter()
        .map(|(control_id, supplied_uuid)| {
            let uuid: Uuid = supplied_uuid.unwrap_or_else(Uuid::new_v4);
            if !used_uuids.insert(uuid) {
                return Err(Error::Invalid(format!(
                    "expected a unique UUID for control {control_id}, got {uuid}"
                )));
            }
            Ok(json!({"uuid": uuid.to_string(), "control-id": control_id}))
        })
        .collect()
}
