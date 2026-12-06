# Generating an SSP

This guide explains how to use Finch to generate a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) in OSCAL 1.1.3 format.

## Using the CLI

**Step 1.** Set the `PROFILE` environment variable to the URL of the OSCAL [profile](../GLOSSARY.md#profile). This example uses the [NIST SP 800-53 Revision 5 low-impact baseline profile](https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json).
The profile selects [controls](../GLOSSARY.md#control) from the NIST [catalog](../GLOSSARY.md#catalog).

```bash
export PROFILE=https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json
```

**Step 2.** Create the SSP with the system details and its first [component](../GLOSSARY.md#component).
This example uses Maycomb Library, a fictitious [hosting platform](../GLOSSARY.md#hosting-platform).
It supplies `ac-2` as the [control ID](../GLOSSARY.md#control-id) for patron portal account management.

```bash
finch create ssp \
  --title "Maycomb Library SSP" \
  --version "0.1.0" \
  --profile "$PROFILE" \
  --system-id maycomb-library \
  --system-name "Maycomb Library" \
  --description "Hosts the library catalog and patron portal." \
  --system-status operational \
  --authorization-boundary "Covers the patron portal and catalog database." \
  --information-type-title "Library patron records" \
  --information-type-description "Patron accounts and borrowing records." \
  --component-title "Patron portal" \
  --component-type software \
  --component-description "Manages patron accounts and catalog access." \
  --component-status operational \
  --control-implementation-description "The portal manages patron account creation and removal." \
  --control ac-2 \
  --output ssp.json
```

Finch sets `last-modified` to the current UTC time and generates the required UUIDs.
Finch writes JSON by default. To write YAML, use `--output-format yaml` and set `--output` to a path such as `ssp.yaml`.
To supply a UUID, use `--ssp-uuid`, `--component-uuid`, or `--control ID=UUID`.
Run `finch create ssp --help` to see all options.

**Step 3.** Print the SSP by passing its path to `--ssp`.

```bash
finch get ssp --ssp ssp.json
```

The `get ssp` command accepts JSON and YAML files. Use `--output-format yaml` to print YAML. The default output is JSON.
