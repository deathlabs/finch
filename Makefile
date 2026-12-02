# ---------------------------------------------------------
# Set default values.
# ---------------------------------------------------------

.DEFAULT_GOAL := build
SBOM_FILE ?= sbom.json
SCAN_FILE ?= scan.json
GRYPE_FAILURE_THRESHOLD ?= high
MAPPINGS_SCHEMA_FILE ?= mappings.schema.json
MAPPINGS_SCHEMA_PAGE ?= docs/src/content/developer-guide/mappings-file-schema.md

# ---------------------------------------------------------
# Build and install Finch.
# ---------------------------------------------------------

.PHONY: build
.SILENT: build
build:
	cargo install --path .

# ---------------------------------------------------------
# Update dependencies.
# ---------------------------------------------------------

.PHONY: update
.SILENT: update
update:
	cargo update

# ---------------------------------------------------------
# Generate the mappings file schema documentation.
# ---------------------------------------------------------

.PHONY: schema
.SILENT: schema
schema:
	cargo run --quiet -- get schema > "$(MAPPINGS_SCHEMA_FILE)"
	uv run --project docs/src --frozen jsonschema-markdown \
		--no-empty-columns \
		"$(MAPPINGS_SCHEMA_FILE)" \
		> "$(MAPPINGS_SCHEMA_PAGE)"

# ---------------------------------------------------------
# Check Rust formatting and run Clippy.
# ---------------------------------------------------------

.PHONY: lint
.SILENT: lint
lint:
	cargo +stable fmt --check
	cargo +stable clippy --locked --all-targets -- -D warnings

# ---------------------------------------------------------
# Generate an SBOM for the artifact.
# ---------------------------------------------------------

.PHONY: sbom
.SILENT: sbom
sbom:
	syft dir:. -o "cyclonedx-json=$(SBOM_FILE)"

# ---------------------------------------------------------
# Scan the artifact's SBOM.
# ---------------------------------------------------------

.PHONY: scan
.SILENT: scan
scan: sbom
	grype "sbom:$(SBOM_FILE)" \
		--fail-on "$(GRYPE_FAILURE_THRESHOLD)" \
		-o table \
		-o "cyclonedx-json=$(SCAN_FILE)"

# ---------------------------------------------------------
# Serve the docs locally.
# ---------------------------------------------------------

.PHONY: docs
.SILENT: docs
docs:
	./scripts/docs.sh
