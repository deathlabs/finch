use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chrono::Utc;
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use serde::Serialize;

use crate::error::Error;
use crate::model::MappingsFile;
use crate::ops::{
    self, CreateComponent, DeleteComponent, DeleteControl, DeleteRule, GetComponent, GetControl,
    GetRule, MapControl, MapRule,
};
use crate::{mcp, schema, ssp, store, suppressions, tui};

#[derive(Parser)]
#[command(
    about = "Shape what your scanners can see.",
    version,
    next_display_order = 1
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(
        about = "Create an SSP, mappings file, or scanner suppression file.",
        alias = "generate",
        args_conflicts_with_subcommands = true,
        subcommand_negates_reqs = true
    )]
    Create {
        #[command(subcommand)]
        artifact: Option<CreateArtifact>,
        #[command(flatten)]
        suppression: Option<SuppressionOptions>,
    },
    #[command(about = "Add components, controls, and rules to a mappings file.")]
    Add {
        #[arg(long, value_name = "PATH", default_value = "mappings.yaml")]
        mappings_file: PathBuf,
        #[command(subcommand)]
        entry: AddEntry,
    },
    #[command(about = "Get information about mappings files.")]
    Get {
        #[command(subcommand)]
        entry: GetEntry,
    },
    #[command(about = "Delete components, controls, and rules from a mappings file.")]
    Delete {
        #[arg(long, value_name = "PATH", default_value = "mappings.yaml")]
        mappings_file: PathBuf,
        #[command(subcommand)]
        entry: DeleteEntry,
    },
    #[command(about = "Start an interactive interface.")]
    Start {
        #[command(subcommand)]
        interface: StartInterface,
    },
}

#[derive(Subcommand)]
enum CreateArtifact {
    /// Create a draft OSCAL System Security Plan.
    Ssp {
        #[arg(long, help = "Name of the system")]
        system_name: String,
        #[arg(long, help = "Description of the system")]
        description: String,
        #[arg(
            long,
            value_name = "URI",
            help = "Profile URI reference, relative to the output SSP if local"
        )]
        profile: String,
        #[arg(
            long = "control",
            value_name = "ID",
            required = true,
            help = "Control ID from the profile (repeatable)"
        )]
        controls: Vec<String>,
        #[arg(long, value_name = "PATH", help = "Path for the new SSP JSON file")]
        output: PathBuf,
    },
    /// Create an empty mappings file with metadata from an SSP.
    MappingsFile {
        #[arg(long, value_name = "PATH", help = "Path to an OSCAL SSP JSON file")]
        ssp: PathBuf,
        #[arg(long, value_name = "PATH", help = "Path for the new mappings file")]
        output: PathBuf,
    },
    /// Create scanner suppression files from a mappings file.
    Suppression(SuppressionOptions),
}

#[derive(Args)]
struct SuppressionOptions {
    #[arg(long, value_name = "PATH", help = "Path to the mappings file")]
    mappings_file: PathBuf,
    #[arg(long, default_value = "zap", help = "Scanner to use (zap or grype)")]
    tool: String,
    #[arg(
        long,
        value_name = "PATH",
        default_value = "finch-out",
        help = "Directory for the generated files"
    )]
    output_dir: PathBuf,
}

#[derive(Subcommand)]
enum StartInterface {
    /// Start the TUI
    Tui {
        #[arg(
            short,
            long,
            value_name = "PATH",
            help = "Path to an OSCAL SSP JSON file"
        )]
        ssp: PathBuf,
        #[arg(
            long,
            value_name = "PATH",
            help = "Load ZAP rule IDs, one numeric ID per line"
        )]
        rules_file_zap: Option<PathBuf>,
        #[arg(
            long,
            value_name = "PATH",
            help = "Load Grype vulnerability IDs, one ID per line"
        )]
        rules_file_grype: Option<PathBuf>,
    },
    /// Start the MCP server over HTTP
    Mcp {
        #[arg(long, default_value_t = 8765)]
        port: u16,
        #[arg(long, value_name = "PATH", default_value = "mappings.yaml")]
        mappings_file: PathBuf,
    },
}

#[derive(Subcommand)]
enum GetEntry {
    #[command(about = "Print the schema for mappings files in JSON.")]
    Schema,
    #[command(about = "Print one component or all components with their mappings.")]
    Component {
        #[arg(
            long,
            help = "Name of the component to print. Omit to print all components."
        )]
        component_name: Option<String>,
        #[command(flatten)]
        options: GetOptions,
    },
    #[command(about = "Print an implemented control ID.")]
    Control {
        #[command(flatten)]
        input: GetControl,
        #[command(flatten)]
        options: GetOptions,
    },
    #[command(about = "Print a rule-to-component mapping.")]
    Rule {
        #[command(flatten)]
        input: GetRule,
        #[command(flatten)]
        options: GetOptions,
    },
}

#[derive(Args)]
struct GetOptions {
    #[arg(long, value_name = "PATH", default_value = "mappings.yaml")]
    mappings_file: PathBuf,
    #[arg(short = 'o', long, value_enum, default_value = "json")]
    output_format: OutputFormat,
}

#[derive(Clone, Copy, ValueEnum)]
enum OutputFormat {
    Json,
    Yaml,
}

#[derive(Subcommand)]
enum AddEntry {
    /// Add a named component.
    Component(CreateComponent),
    /// Add a control to an existing component
    Control(MapControl),
    /// Add a rule to an existing component
    Rule(MapRule),
}

#[derive(Subcommand)]
enum DeleteEntry {
    /// Delete a component
    Component(DeleteComponent),
    /// Delete a control from a component
    Control(DeleteControl),
    /// Delete a rule-to-component mapping
    Rule(DeleteRule),
}

pub fn run() -> ExitCode {
    let mut command: clap::Command = Cli::command();
    // Clap adds the built-in help subcommand during build.
    command.build();
    let matches: clap::ArgMatches = command
        .mut_subcommand("help", |help| help.display_order(0))
        .get_matches();
    let cli: Cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    let result: Result<(), Error> = match cli.command {
        Command::Add {
            mappings_file,
            entry,
        } => store::update(&mappings_file, |document| match entry {
            AddEntry::Component(input) => ops::create_component(&mut document.components, &input),
            AddEntry::Control(input) => ops::map_control(&mut document.components, &input),
            AddEntry::Rule(input) => ops::map_rule(&mut document.components, &input),
        }),
        Command::Delete {
            mappings_file,
            entry,
        } => store::update(&mappings_file, |document| match entry {
            DeleteEntry::Component(input) => {
                ops::delete_component(&mut document.components, &input)
            }
            DeleteEntry::Control(input) => ops::delete_control(&mut document.components, &input),
            DeleteEntry::Rule(input) => ops::delete_rule(&mut document.components, &input),
        }),
        Command::Create {
            artifact:
                Some(CreateArtifact::Ssp {
                    system_name,
                    description,
                    profile,
                    controls,
                    output,
                }),
            ..
        } => ssp::generate(&system_name, &description, &profile, &controls, &output),
        Command::Create {
            artifact: Some(CreateArtifact::MappingsFile { ssp, output }),
            ..
        } => ssp::load(&ssp)
            .map_err(|error| {
                Error::Invalid(format!(
                    "expected a readable SSP at {}: {error}",
                    ssp.display()
                ))
            })
            .and_then(|plan| store::create(&output, &MappingsFile::from_plan(&plan, Vec::new()))),
        Command::Create {
            artifact: Some(CreateArtifact::Suppression(options)),
            ..
        }
        | Command::Create {
            artifact: None,
            suppression: Some(options),
        } => generate_suppressions(&options.mappings_file, &options.tool, &options.output_dir),
        Command::Create { .. } => Err(Error::Invalid(
            "expected a create subcommand or --mappings-file".to_owned(),
        )),
        Command::Start { interface } => {
            match interface {
                StartInterface::Tui {
                    ssp,
                    rules_file_zap,
                    rules_file_grype,
                } => {
                    if let Err(error) =
                        tui::run(&ssp, rules_file_zap.as_deref(), rules_file_grype.as_deref())
                    {
                        eprintln!("Failed to start the TUI: {error}");
                        return ExitCode::FAILURE;
                    }
                }
                StartInterface::Mcp {
                    port,
                    mappings_file,
                } => {
                    if mcp::run(port, &mappings_file).is_err() {
                        return ExitCode::FAILURE;
                    }
                }
            }
            return ExitCode::SUCCESS;
        }
        Command::Get {
            entry:
                GetEntry::Component {
                    component_name,
                    options,
                },
        } => match component_name {
            Some(component_name) => {
                let input: GetComponent = GetComponent { component_name };
                print_entry(&options, |document| {
                    ops::get_component(&document.components, &input)
                })
            }
            None => print_entry(&options, |document| Ok(document.components.as_slice())),
        },
        Command::Get {
            entry: GetEntry::Control { input, options },
        } => print_entry(&options, |document| {
            ops::get_control(&document.components, &input)
        }),
        Command::Get {
            entry: GetEntry::Rule { input, options },
        } => print_entry(&options, |document| {
            ops::get_rule(&document.components, &input)
        }),
        Command::Get {
            entry: GetEntry::Schema,
        } => {
            let result: io::Result<()> = (|| {
                let mut output: io::StdoutLock<'_> = io::stdout().lock();
                serde_json::to_writer_pretty(&mut output, &schema::mappings())?;
                writeln!(output)?;
                Ok(())
            })();
            if let Err(error) = result {
                eprintln!("Failed to write the mappings schema: {error}");
                return ExitCode::FAILURE;
            }
            return ExitCode::SUCCESS;
        }
    };
    if let Err(error) = result {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn generate_suppressions(mappings_file: &Path, tool: &str, output_dir: &Path) -> Result<(), Error> {
    let summary: suppressions::Summary =
        suppressions::generate(mappings_file, tool, output_dir, Utc::now().date_naive())?;
    let mut output: io::StdoutLock<'_> = io::stdout().lock();
    writeln!(
        output,
        "wrote {} files to {} ({} {} rules suppressed)",
        summary.file_count,
        output_dir.display(),
        summary.rule_count,
        summary.scanner.name().to_ascii_uppercase()
    )?;
    output.flush()?;
    Ok(())
}

fn print_entry<T: Serialize + ?Sized>(
    options: &GetOptions,
    find: impl FnOnce(&MappingsFile) -> Result<&T, Error>,
) -> Result<(), Error> {
    let document: MappingsFile = store::load(&options.mappings_file)?;
    let entry: &T = find(&document)?;
    let mut output: io::StdoutLock<'_> = io::stdout().lock();
    match options.output_format {
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut output, entry).map_err(io::Error::from)?;
            writeln!(output)?;
        }
        OutputFormat::Yaml => serde_yaml_ng::to_writer(&mut output, entry)?,
    }
    output.flush()?;
    Ok(())
}
