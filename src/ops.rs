//! Mutate an in-memory mappings document. File-backed callers should perform
//! these operations inside [crate::store::update].
//!
//! Add operations return [Error::AlreadyExists] for duplicates. Operations leave
//! the document unchanged on error.

mod delete;

pub use crate::model::validate_expiry;
pub use delete::{
    DeleteComponent, DeleteControl, DeleteRule, delete_component, delete_control, delete_rule,
};

use chrono::{NaiveDate, Utc};
use clap::Args;
use schemars::JsonSchema;
use serde::Deserialize;
use uuid::Uuid;

use crate::catalog::Scanner;
use crate::error::Error;
use crate::model::{Component, RuleToComponentMapping, ScannerRules};

/// Input for getting a [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
#[derive(Args, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetComponent {
    /// Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long, help = "Name of the component")]
    pub component_name: String,
}

/// Get the component with the specified name.
pub fn get_component<'a>(
    components: &'a [Component],
    input: &GetComponent,
) -> Result<&'a Component, Error> {
    let index: usize = find_component_index(components, &input.component_name)?;
    Ok(&components[index])
}

/// Input for getting an implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control).
#[derive(Args, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetControl {
    /// Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long, help = "Name of the component")]
    pub component_name: String,
    /// ID of the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control).
    #[arg(long, help = "ID of the implemented control")]
    pub control: String,
}

/// Input for getting a [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).
#[derive(Args, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetRule {
    /// Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long, help = "Name of the component")]
    pub component_name: String,
    /// ID of the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control).
    #[arg(long, help = "ID of the implemented control")]
    pub control: String,
    /// Name of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).
    #[arg(long, help = "Name of the scanner")]
    pub scanner: String,
    /// ID of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule.
    #[arg(long, help = "ID of the scanner rule")]
    pub rule: String,
}

/// Get the stored control ID from the named component.
pub fn get_control<'a>(components: &'a [Component], input: &GetControl) -> Result<&'a str, Error> {
    let control: &str = non_empty(&input.control, "control ID")?;
    let index: usize = find_component_index(components, &input.component_name)?;
    find_control(&components[index], control)
}

/// Get a mapping by component, scanner, normalized rule ID, and control.
pub fn get_rule<'a>(
    components: &'a [Component],
    input: &GetRule,
) -> Result<&'a RuleToComponentMapping, Error> {
    let index: usize = find_component_index(components, &input.component_name)?;
    let component: &Component = &components[index];
    let (group, rule): (usize, usize) =
        find_rule_indices(component, &input.control, &input.scanner, &input.rule)?;
    Ok(&component.rules[group].rules[rule])
}

fn find_rule_indices(
    component: &Component,
    control: &str,
    scanner: &str,
    rule: &str,
) -> Result<(usize, usize), Error> {
    let control: &str = non_empty(control, "control ID")?;
    let scanner: Scanner = Scanner::find(scanner)?;
    let id: String = scanner.normalize_rule(rule)?;
    let mut matches: Option<(usize, usize)> = None;
    for (group_index, group) in component.rules.iter().enumerate() {
        if !scanner.name().eq_ignore_ascii_case(&group.tool) {
            continue;
        }
        for (rule_index, rule) in group.rules.iter().enumerate() {
            if rule.control != control
                || !scanner
                    .normalize_rule(&rule.id)
                    .is_ok_and(|existing| existing == id)
            {
                continue;
            }
            if matches.replace((group_index, rule_index)).is_some() {
                return Err(Error::Invalid(format!(
                    "expected one {} rule {id:?} citing control {control:?} on {:?}, but found multiple",
                    scanner.name(),
                    component.title
                )));
            }
        }
    }
    matches.ok_or_else(|| {
        Error::NotFound(format!(
            "expected an existing {} rule {id:?} citing control {control:?} on {:?}",
            scanner.name(),
            component.title
        ))
    })
}

/// Input for adding a [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
#[derive(Args, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateComponent {
    /// Name of the new [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long)]
    pub component_name: String,
    /// Type of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long = "type")]
    pub component_type: String,
    /// Description of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long)]
    pub description: String,
    /// Purpose of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long)]
    pub purpose: String,
}

/// Input for associating an implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) with a [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
#[derive(Args, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MapControl {
    /// Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long)]
    pub component_name: String,
    /// ID of the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control).
    #[arg(long)]
    pub control: String,
}

/// Input for adding a [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).
#[derive(Args, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MapRule {
    /// Name of the [component](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#component).
    #[arg(long)]
    pub component_name: String,
    /// ID of the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) that supports this [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).
    #[arg(long)]
    pub control: String,
    /// Name of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner).
    #[arg(long)]
    pub scanner: String,
    /// ID of the [scanner](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#scanner) rule.
    #[arg(long)]
    pub rule: String,
    /// [Justification](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#justification) for how the implemented [control](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#control) mitigates the [risk](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#risk) associated with the rule.
    #[arg(long)]
    pub justification: String,
    /// [Expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry) in YYYY-MM-DD format. Use the current UTC date or a later date.
    #[arg(long, value_name = "YYYY-MM-DD")]
    pub expiry: String,
}

/// Add a component. Its name must be unique within the document.
pub fn create_component(
    components: &mut Vec<Component>,
    input: &CreateComponent,
) -> Result<(), Error> {
    let title: &str = non_empty(&input.component_name, "component name")?;
    let component_type: &str = non_empty(&input.component_type, "component type")?;
    let description: &str = non_empty(&input.description, "description")?;
    let purpose: &str = non_empty(&input.purpose, "purpose")?;
    if components.iter().any(|component| component.title == title) {
        return Err(Error::AlreadyExists(format!(
            "expected a new component name, but {title:?} already exists"
        )));
    }
    components.push(Component {
        uuid: Uuid::new_v4().to_string(),
        title: title.to_owned(),
        component_type: component_type.to_owned(),
        description: description.to_owned(),
        purpose: purpose.to_owned(),
        controls: Vec::new(),
        rules: Vec::new(),
    });
    Ok(())
}

/// Fields to change on an existing component.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateComponent {
    /// Current component name.
    pub component_name: String,
    pub new_name: Option<String>,
    pub component_type: Option<String>,
    pub description: Option<String>,
    pub purpose: Option<String>,
}

/// Update component fields while preserving its identity and associations.
pub fn update_component(
    components: &mut [Component],
    input: &UpdateComponent,
) -> Result<(), Error> {
    let index: usize = find_component_index(components, &input.component_name)?;
    if input.new_name.is_none()
        && input.component_type.is_none()
        && input.description.is_none()
        && input.purpose.is_none()
    {
        return Err(Error::Invalid(
            "expected at least one component field to update".into(),
        ));
    }

    let mut component: Component = components[index].clone();
    if let Some(name) = &input.new_name {
        let title: &str = non_empty(name, "new component name")?;
        if components
            .iter()
            .enumerate()
            .any(|(other, component)| other != index && component.title == title)
        {
            return Err(Error::AlreadyExists(format!(
                "expected a unique component name, but {title:?} already exists"
            )));
        }
        component.title = title.to_owned();
    }
    if let Some(component_type) = &input.component_type {
        component.component_type = non_empty(component_type, "component type")?.to_owned();
    }
    if let Some(description) = &input.description {
        component.description = non_empty(description, "description")?.to_owned();
    }
    if let Some(purpose) = &input.purpose {
        component.purpose = non_empty(purpose, "purpose")?.to_owned();
    }
    components[index] = component;
    Ok(())
}

/// Associate a control ID with an existing component.
pub fn map_control(components: &mut [Component], input: &MapControl) -> Result<(), Error> {
    let control: &str = non_empty(&input.control, "control ID")?;
    let component: &mut Component = find_component(components, &input.component_name)?;
    if component
        .controls
        .iter()
        .any(|existing| existing == control)
    {
        return Err(Error::AlreadyExists(format!(
            "control {control:?} is already associated with {:?}",
            component.title
        )));
    }
    component.controls.push(control.to_owned());
    Ok(())
}

/// Add a rule for a control the component already implements. Within the
/// component, the scanner, normalized rule ID and control identify a mapping.
pub fn map_rule(components: &mut [Component], input: &MapRule) -> Result<(), Error> {
    let (scanner, rule_to_component_mapping): (Scanner, RuleToComponentMapping) =
        input.validated(Utc::now().date_naive())?;
    let component: &mut Component = find_component(components, &input.component_name)?;
    require_control(component, &rule_to_component_mapping.control)?;

    for group in &component.rules {
        if !scanner.name().eq_ignore_ascii_case(&group.tool) {
            continue;
        }
        for existing in &group.rules {
            if existing.control == rule_to_component_mapping.control
                && scanner.normalize_rule(&existing.id)? == rule_to_component_mapping.id
            {
                return Err(Error::AlreadyExists(format!(
                    "expected a new mapping for scanner {:?}, rule {:?}, and control {:?}",
                    scanner.name(),
                    rule_to_component_mapping.id,
                    rule_to_component_mapping.control
                )));
            }
        }
    }
    if let Some(group) = component
        .rules
        .iter_mut()
        .find(|group| scanner.name().eq_ignore_ascii_case(&group.tool))
    {
        group.rules.push(rule_to_component_mapping);
    } else {
        component.rules.push(ScannerRules {
            tool: scanner.name().to_owned(),
            rules: vec![rule_to_component_mapping],
        });
    }
    Ok(())
}

impl MapRule {
    fn validated(&self, today: NaiveDate) -> Result<(Scanner, RuleToComponentMapping), Error> {
        let scanner: Scanner = Scanner::find(&self.scanner)?;
        let id: String = scanner.normalize_rule(&self.rule)?;
        let control: &str = non_empty(&self.control, "control ID")?;
        let justification: &str = non_empty(&self.justification, "justification")?;
        let expiry: NaiveDate = validate_expiry(&self.expiry)?;
        if expiry < today {
            return Err(Error::Invalid(format!(
                "expected an expiry date on or after {today} (UTC)"
            )));
        }
        Ok((
            scanner,
            RuleToComponentMapping {
                id,
                control: control.to_owned(),
                justification: justification.to_owned(),
                expiry: expiry.format("%Y-%m-%d").to_string(),
            },
        ))
    }
}

/// Date-based state of a [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpiryState {
    /// The supplied date is on or before the [expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry).
    Valid,
    /// The supplied date is after the [expiry](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#expiry).
    Expired,
}

/// Classify a [mapping](https://github.com/deathlabs/finch/blob/main/docs/src/content/GLOSSARY.md#mapping) by date for the
/// [Mapping state machine](https://github.com/deathlabs/finch/blob/main/docs/src/content/developer-guide/state-machines.md#mapping).
pub fn classify_expiry(
    rule_to_component_mapping: &RuleToComponentMapping,
    date: NaiveDate,
) -> Result<ExpiryState, Error> {
    let expiry: NaiveDate = validate_expiry(&rule_to_component_mapping.expiry)?;
    if expiry < date {
        return Ok(ExpiryState::Expired);
    }
    Ok(ExpiryState::Valid)
}

pub(crate) fn non_empty<'a>(value: &'a str, field: &str) -> Result<&'a str, Error> {
    let value: &str = value.trim();
    if value.is_empty() {
        return Err(Error::Invalid(format!("expected a non-empty {field}")));
    }
    Ok(value)
}

pub(crate) fn require_control(component: &Component, control: &str) -> Result<(), Error> {
    find_control(component, control)?;
    Ok(())
}

fn find_control<'a>(component: &'a Component, control: &str) -> Result<&'a str, Error> {
    component
        .controls
        .iter()
        .map(String::as_str)
        .find(|existing| *existing == control)
        .ok_or_else(|| {
            Error::NotFound(format!(
                "expected control {control:?} to be associated with {:?}",
                component.title
            ))
        })
}

fn find_component<'a>(
    components: &'a mut [Component],
    name: &str,
) -> Result<&'a mut Component, Error> {
    let index: usize = find_component_index(components, name)?;
    Ok(&mut components[index])
}

fn find_component_index(components: &[Component], name: &str) -> Result<usize, Error> {
    let name: &str = non_empty(name, "component name")?;
    let mut matches = components
        .iter()
        .enumerate()
        .filter(|(_, component)| component.title == name);
    let (index, _): (usize, &Component) = matches
        .next()
        .ok_or_else(|| Error::NotFound(format!("expected an existing component named {name:?}")))?;
    if matches.next().is_some() {
        return Err(Error::Invalid(format!(
            "expected one component named {name:?}, but found multiple"
        )));
    }
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn component_input() -> CreateComponent {
        CreateComponent {
            component_name: "Gateway".to_owned(),
            component_type: "service".to_owned(),
            description: "Example gateway".to_owned(),
            purpose: "Filter requests".to_owned(),
        }
    }

    fn control_input() -> MapControl {
        MapControl {
            component_name: "Gateway".to_owned(),
            control: "sc-7".to_owned(),
        }
    }

    fn rule_input() -> MapRule {
        MapRule {
            component_name: "Gateway".to_owned(),
            scanner: "zap".to_owned(),
            rule: "010038".to_owned(),
            control: "sc-7".to_owned(),
            justification: "Example justification".to_owned(),
            expiry: Utc::now().date_naive().succ_opt().unwrap().to_string(),
        }
    }

    #[test]
    fn expiry_is_inclusive() {
        let input: MapRule = MapRule {
            expiry: "2028-02-29".to_owned(),
            ..rule_input()
        };
        let expiry: NaiveDate = NaiveDate::from_ymd_opt(2028, 2, 29).unwrap();
        let next_day: NaiveDate = expiry.succ_opt().unwrap();
        let (_, mut rule_to_component_mapping): (Scanner, RuleToComponentMapping) =
            input.validated(expiry).unwrap();
        assert!(input.validated(expiry.pred_opt().unwrap()).is_ok());
        assert!(matches!(input.validated(next_day), Err(Error::Invalid(_))));
        for (day, expected) in [(28, ExpiryState::Valid), (29, ExpiryState::Valid)] {
            let date: NaiveDate = NaiveDate::from_ymd_opt(2028, 2, day).unwrap();
            assert_eq!(
                classify_expiry(&rule_to_component_mapping, date).unwrap(),
                expected
            );
        }
        assert_eq!(
            classify_expiry(&rule_to_component_mapping, next_day).unwrap(),
            ExpiryState::Expired
        );
        rule_to_component_mapping.expiry = "2027-02-29".to_owned();
        assert!(matches!(
            classify_expiry(&rule_to_component_mapping, next_day),
            Err(Error::Invalid(_))
        ));
    }

    #[test]
    fn create_component_rejects_empty_fields_and_duplicates() {
        let mut components: Vec<Component> = Vec::new();
        for input in [
            CreateComponent {
                component_name: " ".to_owned(),
                ..component_input()
            },
            CreateComponent {
                component_type: " ".to_owned(),
                ..component_input()
            },
            CreateComponent {
                description: " ".to_owned(),
                ..component_input()
            },
            CreateComponent {
                purpose: " ".to_owned(),
                ..component_input()
            },
        ] {
            assert!(matches!(
                create_component(&mut components, &input),
                Err(Error::Invalid(_))
            ));
        }
        assert!(components.is_empty());

        let input: CreateComponent = component_input();
        create_component(&mut components, &input).unwrap();
        let original: Vec<Component> = components.clone();
        assert!(matches!(
            create_component(&mut components, &input),
            Err(Error::AlreadyExists(_))
        ));
        assert_eq!(components, original);
    }

    #[test]
    fn map_control_rejects_invalid_missing_and_duplicate_entries() {
        let mut components: Vec<Component> = Vec::new();
        let input: MapControl = control_input();
        assert!(matches!(
            map_control(&mut components, &input),
            Err(Error::NotFound(_))
        ));
        create_component(&mut components, &component_input()).unwrap();

        let empty: MapControl = MapControl {
            control: " ".to_owned(),
            ..control_input()
        };
        assert!(matches!(
            map_control(&mut components, &empty),
            Err(Error::Invalid(_))
        ));
        map_control(&mut components, &input).unwrap();
        assert!(matches!(
            map_control(&mut components, &input),
            Err(Error::AlreadyExists(_))
        ));
        assert_eq!(components[0].controls, ["sc-7"]);
    }

    #[test]
    fn mapping_operations_require_one_named_component() {
        let mut components: Vec<Component> = Vec::new();
        create_component(&mut components, &component_input()).unwrap();
        components.push(components[0].clone());
        let original: Vec<Component> = components.clone();
        assert!(matches!(
            map_control(&mut components, &control_input()),
            Err(Error::Invalid(_))
        ));
        assert!(matches!(
            map_rule(&mut components, &rule_input()),
            Err(Error::Invalid(_))
        ));
        assert_eq!(components, original);
    }

    #[test]
    fn map_rule_rejects_missing_component_and_control() {
        let mut components: Vec<Component> = Vec::new();
        let input: MapRule = rule_input();
        assert!(matches!(
            map_rule(&mut components, &input),
            Err(Error::NotFound(_))
        ));
        create_component(&mut components, &component_input()).unwrap();
        let original: Vec<Component> = components.clone();
        assert!(matches!(
            map_rule(&mut components, &input),
            Err(Error::NotFound(_))
        ));
        assert_eq!(components, original);
    }

    #[test]
    fn map_rule_rejects_invalid_inputs_and_normalized_duplicates() {
        let mut components: Vec<Component> = Vec::new();
        create_component(&mut components, &component_input()).unwrap();
        map_control(&mut components, &control_input()).unwrap();
        for input in [
            MapRule {
                scanner: "other".to_owned(),
                ..rule_input()
            },
            MapRule {
                rule: "10038a".to_owned(),
                ..rule_input()
            },
            MapRule {
                expiry: "2027-02-29".to_owned(),
                ..rule_input()
            },
            MapRule {
                expiry: "2028-2-29".to_owned(),
                ..rule_input()
            },
            MapRule {
                expiry: "2000-01-01".to_owned(),
                ..rule_input()
            },
            MapRule {
                justification: " ".to_owned(),
                ..rule_input()
            },
        ] {
            assert!(matches!(
                map_rule(&mut components, &input),
                Err(Error::Invalid(_))
            ));
        }
        assert!(components[0].rules.is_empty());
        map_rule(&mut components, &rule_input()).unwrap();
        let original: Vec<Component> = components.clone();
        let duplicate: MapRule = MapRule {
            scanner: "ZAP".to_owned(),
            rule: "10038".to_owned(),
            ..rule_input()
        };
        assert!(matches!(
            map_rule(&mut components, &duplicate),
            Err(Error::AlreadyExists(_))
        ));
        assert_eq!(components, original);
        assert_eq!(components[0].rules[0].rules[0].id, "10038");
    }
}
