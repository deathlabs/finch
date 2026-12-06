# Changelog

## 0.1.2

### Added

* Added `finch create ssp` in 0.1.2 to create a draft OSCAL [system security plan](docs/src/content/GLOSSARY.md#system-security-plan). It uses the system details, [profile](docs/src/content/GLOSSARY.md#profile), [component](docs/src/content/GLOSSARY.md#component), and [control IDs](docs/src/content/GLOSSARY.md#control-id) supplied by the caller. Finch sets the timestamp and generates required UUIDs where needed. Finch 0.1.1 could read existing plans.
* Added `finch get ssp --ssp PATH` in 0.1.2 to print the complete SSP. Finch 0.1.1 read SSPs through the interactive workflow.
* Finch 0.1.2 defaults to JSON output on every `get` and `create` command. Use `--output-format yaml` to select YAML. Finch 0.1.1 supported format selection on `get component`, `get control`, and `get rule`.
* Added `finch create suppression` in 0.1.2 for Grype and ZAP [suppressions](docs/src/content/GLOSSARY.md#suppression).
* In 0.1.2, `finch get component` lists all [components](docs/src/content/GLOSSARY.md#component) in a [mappings file](docs/src/content/GLOSSARY.md#mappings-file) when you omit `--component-name`. In 0.1.1, the flag was required.
* Added `finch create mappings-file` in 0.1.2. The command creates an empty mappings file with metadata from an SSP. Finch 0.1.1 used the interactive workflow to create files from an SSP.
* The Finch 0.1.2 [TUI](docs/src/content/GLOSSARY.md#tui) loads rule IDs from `--rules-file-zap` and `--rules-file-grype`. Enter IDs manually when no file is supplied. Finch 0.1.1 included 10 ZAP rule IDs.

### Changed

* Finch 0.1.2 requires `--ssp` when starting the TUI and opens at **Part 1. Create a Component**. Finch 0.1.1 prompted for the SSP path when `--ssp` was omitted.
* Finch 0.1.2 labels Part 3 **Map Rules to Component**. Finch 0.1.1 called this stage **Map Rules to Controls**.
* Finch 0.1.2 saves each [control](docs/src/content/GLOSSARY.md#control) in `controls` with its ID and a `mitigates` list. Each rule names its [scanner](docs/src/content/GLOSSARY.md#scanner). Finch 0.1.1 used separate component-level lists for control IDs and rules. Finch 0.1.2 can also read that format.
* Finch 0.1.2 uses `finch create` for SSPs and suppressions and accepts `finch generate` as an alias. Its top-level help lists `help` first and `start` last. Finch 0.1.1 listed `start` first and `help` last.

### Fixed

* Restored suppression file creation in 0.1.2 with `finch create --mappings-file`. Finch 0.1.1 could not generate Grype or ZAP suppressions.
* Finch 0.1.2 reports an unreadable or invalid SSP before opening the TUI. Finch 0.1.1 opened the TUI and displayed the error there. The startup error prefix in 0.1.2 is `Failed to start the TUI`.
* The Finch 0.1.2 TUI shows the current part at every terminal width. Finch 0.1.1 showed all parts in wide terminals.
* Finch 0.1.2 validates [expiry](docs/src/content/GLOSSARY.md#expiry) dates when it reads or saves a mappings file. Finch 0.1.1 accepted invalid calendar dates when it loaded mappings.
* The Finch 0.1.2 TUI requires at least one implemented control before continuing from Part 2. Finch 0.1.1 allowed an empty selection.
* Finch 0.1.2 requires new rule-to-component mappings to expire on or after the current UTC date. Finch 0.1.1 allowed adding expired mappings.

## [0.1.1] - 2026-12-01

### Changed

* Replaced the canonical `RuleMapping` model from version 0.1.0 with `RuleToComponentMapping` in version 0.1.1. The deprecated name remains as a compatibility alias.
* Standardized rule-to-component [mapping](docs/src/content/GLOSSARY.md#mapping) terminology throughout Finch interfaces, schemas, and documentation.

## [0.1.0] - 2026-12-01

### Added
- Added a Rust-based implementation.

[0.1.1]: https://github.com/deathlabs/finch/compare/0.1.0...0.1.1
[0.1.0]: https://github.com/deathlabs/finch/releases/tag/0.1.0
