# Generating an SSP

This guide explains how to use Finch to generate a [System Security Plan (SSP)](../GLOSSARY.md#system-security-plan) in OSCAL 1.1.3 JSON format.

## Using the CLI

**Step 1.** Set the `PROFILE` environment variable to the URL of the OSCAL [profile](../GLOSSARY.md#profile). This example uses the [NIST SP 800-53 Revision 5 low-impact baseline profile](https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json).
The profile selects [controls](../GLOSSARY.md#control) from the NIST [catalog](../GLOSSARY.md#catalog).

```bash
export PROFILE=https://raw.githubusercontent.com/usnistgov/oscal-content/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_LOW-baseline_profile.json
```

**Step 2.** Run the command below to create the SSP.
This example shows how to create an SSP for Maycomb Library, a fictitious [hosting platform](../GLOSSARY.md#hosting-platform).
It includes `ac-2` for patron portal account management and `cp-9` for library catalog backups.
For the Web Application Firewall (WAF), it includes `sc-7` for filtering requests at the system boundary and `si-4` for detecting suspicious requests.
For more information about the required arguments for `finch create ssp`, run `finch create ssp --help`.

```bash
finch create ssp \
  --system-name "Maycomb Library" \
  --description "Hosts the library catalog and patron portal." \
  --profile "$PROFILE" \
  --control ac-2 \
  --control cp-9 \
  --control sc-7 \
  --control si-4 \
  --output ssp.json
```
