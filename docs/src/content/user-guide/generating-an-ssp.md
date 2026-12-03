# Generating an SSP

This guide explains how to use Finch to generate a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) draft in OSCAL 1.1.3 JSON format.
This guide and the `finch generate ssp` command were added to make it easier to try out Finch against a fictional [hosting platform](../GLOSSARY.md#hosting-platform).

This example creates `ssp.json` for a fictional library. It uses the [NIST SP 800-53 Revision 5 low-impact baseline profile](https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json).

```bash
PROFILE=https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json

finch generate ssp \
  --system-name "Maycomb Library" \
  --description "Hosts the library catalog and patron portal." \
  --profile "$PROFILE" \
  --control ac-2 \
  --control sc-7 \
  --output ssp.json
```

Supply all five options when you generate your own draft.

* `--system-name` sets the system name. Finch adds `SSP` to the name to form the document title.
* `--description` describes what the system does.
* `--profile` supplies a URI reference to the profile. For a local profile, give its path relative to the output file's directory.
* `--control` supplies a [control](../GLOSSARY.md#control) ID. Repeat the option for each ID. Finch checks the ID format. Confirm that the profile includes each ID.
* `--output` sets the path to a new JSON file. Choose a new file name in an existing directory.

Finch assigns fresh UUIDs and sets the last-modified timestamp in UTC. The draft includes an example user, a [component](../GLOSSARY.md#component) for the system, and placeholders for the authorization boundary and control implementation details.

## Open the Draft in Finch

Load the SSP in the [terminal user interface (TUI)](../GLOSSARY.md#tui) to work with the control IDs you supplied.

```bash
finch start tui --ssp ssp.json
```

Follow the [creation guide](creating-a-mappings-file.md) to export a [mappings file](../GLOSSARY.md#mappings-file).
