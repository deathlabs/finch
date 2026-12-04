# Generating an SSP

This guide explains how to use Finch to generate a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) draft in OSCAL 1.1.3 JSON format.
This guide and the `finch generate ssp` command were added to make it easier to try out Finch against a fictional [hosting platform](../GLOSSARY.md#hosting-platform).

**Step 1.** Set the `PROFILE` environment variable to the URL of the OSCAL [profile](../GLOSSARY.md#profile). This example uses the [NIST SP 800-53 Revision 5 low-impact baseline profile](https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json).
The profile selects [controls](../GLOSSARY.md#control) from the NIST [catalog](../GLOSSARY.md#catalog).

```bash
export PROFILE=https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json
```

**Step 2.** Run the command below to create the draft.

```bash
finch generate ssp \
  --system-name "Maycomb Library" \
  --description "Hosts the library catalog and patron portal." \
  --profile "$PROFILE" \
  --control ac-2 \
  --control cp-9 \
  --control sc-7 \
  --control si-4 \
  --output ssp.json
```

The draft covers account management for the patron portal (`ac-2`) and backups of the library catalog (`cp-9`).
The web application firewall (WAF) filters requests at the system boundary (`sc-7`) and detects suspicious requests (`si-4`).

Supply all five options when you generate your own draft.

* `--system-name` sets the system name. Finch adds `SSP` to the name to form the document title.
* `--description` describes what the system does.
* `--profile` supplies a URI reference to the profile. For a local profile, give its path relative to the output file's directory.
* `--control` supplies a [control ID](../GLOSSARY.md#control-id). Repeat the option for each ID. Finch checks the ID format. Confirm that each ID identifies a control in the profile.
* `--output` sets the path to a new JSON file. Choose a new file name in an existing directory.

Finch assigns fresh UUIDs and sets the last-modified timestamp in UTC. The draft includes an example user, a [component](../GLOSSARY.md#component) for the system, and placeholders for the authorization boundary and control implementation details.
