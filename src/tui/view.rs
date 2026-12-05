use rusty_bubbletea::view::{MouseMode, View};
use unicode_width::UnicodeWidthChar;

use super::{
    COMPONENT_TYPES, DEFAULT_DESCRIPTION, DEFAULT_PURPOSE, DEFAULT_TITLE, Selection, Step, TuiModel,
};

use crate::catalog::{SCANNERS, Scanner};

const STAGES: &[&str] = &[
    "Create a Component",
    "Map Controls to Component",
    "Map Rules to Component",
    "Export Mappings",
];

#[derive(Clone, Copy)]
enum Style {
    Plain,
    Accent,
    AccentText,
    Step(usize),
    Detail,
    Error,
    Success,
}

#[derive(Default)]
struct Screen {
    lines: Vec<String>,
    control_rows: Vec<(usize, usize)>,
}

impl Screen {
    fn line(&mut self, model: &TuiModel, text: &str, mut style: Style) {
        let mut line: String = String::new();
        let mut width: usize = 0;
        for character in text.chars().map(|character| {
            if character.is_control() {
                return '�';
            }
            character
        }) {
            let character_width: usize = character.width().unwrap_or(0);
            if width + character_width > model.width && !line.is_empty() {
                self.lines.push(paint(&line, style));
                if let Style::Step(prefix) = style {
                    style = Style::Step(prefix.saturating_sub(line.len()));
                }
                line.clear();
                width = 0;
            }
            line.push(character);
            width += character_width;
        }
        self.lines.push(paint(&line, style));
    }

    fn choices(&mut self, model: &TuiModel, choices: &[&str], cursor: usize) {
        for (index, choice) in choices.iter().enumerate() {
            let prefix: &str = if cursor == index { "> " } else { "  " };
            self.line(model, &format!("{prefix}{choice}"), Style::Plain);
        }
    }

    fn checklist(&mut self, model: &TuiModel) {
        let is_controls: bool = model.step == Step::Controls;
        let (items, selection, label): (&[String], &Selection, &str) = if is_controls {
            (&model.controls, &model.control_selection, "Controls")
        } else {
            (model.matching_rules(), &model.rule_selection, "Rules")
        };
        let count: usize = items.len();
        if count == 0 {
            let message: &str = if is_controls {
                "No controls found in the SSP."
            } else {
                "No rule IDs match the prefix."
            };
            self.line(model, message, Style::Detail);
            return;
        }
        let visible: std::ops::Range<usize> = selection.visible(count, model.height, 15);
        let show_cursor: bool = is_controls || !model.manual_rules;
        for (offset, item) in items[visible.clone()].iter().enumerate() {
            let index: usize = visible.start + offset;
            let prefix: &str = if selection.cursor == index && show_cursor {
                "> "
            } else {
                "  "
            };
            let marker: &str = if selection.selected.contains(item) {
                "[x]"
            } else {
                "[ ]"
            };
            let row: usize = self.lines.len();
            self.line(model, &format!("{prefix}{marker} {item}"), Style::Plain);
            if is_controls {
                self.control_rows
                    .extend((row..self.lines.len()).map(|row| (row, index)));
            }
        }
        if visible.start > 0 || visible.end < count {
            self.line(
                model,
                &format!("{label} {}-{} of {}", visible.start + 1, visible.end, count),
                Style::Detail,
            );
        }
    }
}

impl TuiModel {
    pub(super) fn render(&self) -> View {
        let screen: Screen = self.screen();
        let mut view: View = View::new(&screen.lines.join("\n"));
        view.alt_screen = true;
        view.mouse_mode = MouseMode::MouseModeCellMotion;
        view
    }

    pub(super) fn control_at_row(&self, row: usize) -> Option<usize> {
        self.screen()
            .control_rows
            .into_iter()
            .find_map(|(line, index)| (line == row).then_some(index))
    }

    fn screen(&self) -> Screen {
        let mut screen: Screen = Screen::default();
        screen.line(self, "Finch", Style::Accent);
        screen.line(self, "", Style::Plain);
        self.progress(&mut screen);
        screen.line(self, "", Style::Plain);

        if let Some((prompt, style)) = self.prompt() {
            screen.line(self, &prompt, style);
            self.render_input(&mut screen);
            if !self.message.is_empty() {
                screen.line(self, "", Style::Plain);
                screen.line(self, &self.message, Style::Error);
            }
        } else {
            screen.line(self, &self.message, Style::Success);
        }

        let title: &str = &self.plan.metadata.title;
        let status: String = format!(
            "SSP: {title} | Components Created: {}",
            self.components.len()
        );
        screen.line(self, "", Style::Plain);
        screen.line(self, &status, Style::Detail);
        screen.line(self, "", Style::Plain);
        screen.line(self, self.help(), Style::Detail);
        screen
    }

    fn progress(&self, screen: &mut Screen) {
        let stage: usize = match self.step {
            Step::Title | Step::ComponentType | Step::Description | Step::Purpose => 0,
            Step::Controls => 1,
            Step::Tool
            | Step::Rules
            | Step::RuleControl
            | Step::Justification
            | Step::Expiry
            | Step::AnotherComponent => 2,
            Step::Output | Step::Saved => 3,
        };

        let prefix: String = format!("Part {}.", stage + 1);
        let active_label: String = format!("{prefix} {}", STAGES[stage]);
        screen.line(self, &active_label, Style::Step(prefix.len()));
    }

    fn prompt(&self) -> Option<(String, Style)> {
        let rule_prompt: String;
        let (number, title): (usize, &str) = match self.step {
            Step::Title => (1, "Enter a component title."),
            Step::ComponentType => (2, "Select a component type."),
            Step::Description => (3, "Enter a component description."),
            Step::Purpose => (4, "Enter a component purpose."),
            Step::Controls => (
                1,
                "Select at least one control implemented by the component.",
            ),
            Step::Tool => (1, "Select a scanner."),
            Step::Rules => {
                let scanner: &str = self.scanner().name();
                rule_prompt = if self.is_rule_picker() {
                    format!("Select or enter rules for {scanner}.")
                } else {
                    format!("Enter rules for {scanner} (comma separated).")
                };
                (2, &rule_prompt)
            }
            Step::RuleControl | Step::Justification | Step::Expiry => {
                let rule: &str = &self.rule_batch.ids[self.rule_batch.index];
                let (number, action): (usize, &str) = match self.step {
                    Step::RuleControl => (3, "Select an implemented control for rule"),
                    Step::Justification => (4, "Enter a justification for rule"),
                    _ => (5, "Enter an expiry date (YYYY-MM-DD) for rule"),
                };
                rule_prompt = format!("{action} {rule}.");
                (number, &rule_prompt)
            }
            Step::AnotherComponent => (6, "Add another component (y/N)?"),
            Step::Output => (1, "Enter the mappings file path."),
            Step::Saved => return None,
        };
        let prefix: String = format!("Step {number}.");
        Some((format!("{prefix} {title}"), Style::Step(prefix.len())))
    }

    fn render_input(&self, screen: &mut Screen) {
        if self.busy {
            screen.line(self, "Working...", Style::Detail);
            return;
        }
        if self.step == Step::Rules
            && let Some(catalog) = self.rule_catalog()
        {
            let date: String = catalog
                .snapshot_date
                .map_or_else(String::new, |date| format!(" (as of {date})"));
            let count: usize = catalog.ids.len();
            screen.line(self, &format!("{count} rules loaded{date}"), Style::Detail);
            let filter_prefix: &str = if self.manual_rules { "  " } else { "> " };
            screen.line(
                self,
                &format!("{filter_prefix}Filter by ID prefix: {}", self.rule_prefix),
                Style::Detail,
            );
            screen.checklist(self);
            let manual_prefix: &str = if self.manual_rules { "> " } else { "  " };
            screen.line(
                self,
                &format!(
                    "{manual_prefix}Additional IDs (comma separated): {}",
                    self.input
                ),
                Style::Detail,
            );
            return;
        }
        match self.step {
            Step::ComponentType => screen.choices(self, COMPONENT_TYPES, self.component_type),
            Step::Tool => {
                let choices: Vec<&str> = SCANNERS.iter().copied().map(Scanner::name).collect();
                screen.choices(self, &choices, self.tool);
            }
            Step::RuleControl => {
                let selection: Selection = Selection {
                    cursor: self.rule_batch.control,
                    ..Selection::default()
                };
                let visible: std::ops::Range<usize> =
                    selection.visible(self.component.controls.len(), self.height, 13);
                let cursor: usize = selection.cursor - visible.start;
                let choices: Vec<&str> = self.component.controls[visible]
                    .iter()
                    .map(String::as_str)
                    .collect();
                screen.choices(self, &choices, cursor);
            }
            Step::Controls => screen.checklist(self),
            _ => {
                let placeholder: &str = match self.step {
                    Step::Title => DEFAULT_TITLE,
                    Step::Description => DEFAULT_DESCRIPTION,
                    Step::Purpose => DEFAULT_PURPOSE,
                    _ => "",
                };
                if self.input.is_empty() && !placeholder.is_empty() {
                    screen.line(self, &format!("> {placeholder}"), Style::Detail);
                } else {
                    screen.line(self, &format!("> {}_", self.input), Style::Plain);
                }
            }
        }
    }

    fn help(&self) -> &'static str {
        if self.busy {
            return "ctrl+c: quit";
        }
        match self.step {
            Step::Title => "enter: continue | ctrl+c: quit",
            Step::ComponentType | Step::RuleControl => {
                "enter: continue | ↑/↓: select | esc: back | ctrl+c: quit"
            }
            Step::Controls => {
                "enter: continue | ↑/↓: move | space / click: select | esc: back | ctrl+c: quit"
            }
            Step::Tool => {
                "enter: continue | ↑/↓: select | ctrl+d: finish rules | esc: back | ctrl+c: quit"
            }
            Step::Rules if self.is_rule_picker() => {
                "enter: continue | ↑/↓: move | space: select | type: filter | tab: additional IDs | esc: back | ctrl+c: quit"
            }
            Step::AnotherComponent => {
                "enter: continue | y / n: add another component | ctrl+t: add another tool | esc: back | ctrl+c: quit"
            }
            Step::Output => "enter: save | ctrl+c: quit",
            Step::Saved => "ctrl+r: start over | ctrl+c: quit",
            _ => "enter: continue | esc: back | ctrl+c: quit",
        }
    }
}

fn paint(text: &str, style: Style) -> String {
    if text.is_empty() || std::env::var_os("NO_COLOR").is_some() {
        return text.to_owned();
    }
    let code: &str = match style {
        Style::Plain => return text.to_owned(),
        Style::Accent => "1;38;5;177",
        Style::AccentText => "38;5;177",
        Style::Step(prefix) => {
            let (prefix, title): (&str, &str) = text.split_at(prefix.min(text.len()));
            return paint(prefix, Style::Accent) + &paint(title, Style::AccentText);
        }
        Style::Detail => "38;5;245",
        Style::Error => "1;31",
        Style::Success => "1;32",
    };
    format!("\x1b[{code}m{text}\x1b[0m")
}
