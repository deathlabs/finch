# Glossary

## Catalog

An OSCAL-based document that defines and organizes a set of [controls](#control). One example is the [NIST SP 800-53 Revision 5 catalog](https://github.com/usnistgov/oscal-content/blob/main/nist.gov/SP800-53/rev5/json/NIST_SP-800-53_rev5_catalog.json).

## CLI

Command-Line Interface. A text-based interface that lets a person or script run commands.

## Component

An OSCAL-based representation of a [hosting platform](#hosting-platform) element and the implemented [controls](#control) it supports, as documented in the hosting platform’s [system security plan](#system-security-plan). For example, a Web Application Firewall is a [component](#component) that can support implemented controls from the System and Communications Protection (SC) family.

## Context

One or more components within an [environment](#environment) (e.g., development, test, or production) on a hosting platform.

## Control

The means of managing [risk](#risk) (e.g., policies, procedures, and guidelines) to a hosting platform and the apps on it. A control can be administrative, technical, or physical in nature. A [tenant](#tenant) inherits a hosting platform’s controls when the tenant’s app is deployed on the hosting platform.

## Control ID

An identifier for a [control](#control) in a [catalog](#catalog). For example, `ac-2` identifies Account Management in the OSCAL catalog for NIST SP 800-53 Revision 5.

## Environment

The compute, storage, and networking resources of a hosting platform that have a unique set of IP address space, cryptographic material, and risk thresholds.

## Expiry

The last date on which a [mapping](#mapping) is valid.

## Finding

A result reported by a [scanner](#scanner) when it detects a violation of a rule. A [finding](#finding) can indicate a [vulnerability](#vulnerability), an error in how an app performs a task, or a formatting inconsistency that could make it difficult to update an app.

## Hosting platform

The compute, storage, and networking resources required to host one or more apps. A hosting platform is an Information System. Each hosting platform has one system security plan.

## Justification

An explanation of why an implemented control mitigates the risk associated with a scanner rule.

## Mapping

A control-to-component mapping associates an implemented [control](#control) with a [component](#component). A rule-to-component mapping associates a [scanner](#scanner) rule with a component whose implemented control mitigates the rule's risk. It identifies the control and includes a [justification](#justification) and an [expiry](#expiry).

## Mappings file

A file that records mappings. The [security team](#security-team) reviews proposed mappings. Finch uses the file to generate [suppressions](#suppression).

## Mappings file version

A tagged version of a [mappings file](#mappings-file) for one environment of one hosting platform. Components and controls can differ between environments.

## MCP

Model Context Protocol. An open standard that lets Artificial Intelligence access external tools and data through an [MCP server](#mcp-server).

## MCP server

A program that uses MCP to make tools, data, or reusable prompts available to clients.

## Mitigation

The result when an implemented control reduces the likelihood or impact of harm from a [threat](#threat) or vulnerability.

## Platform team

The people responsible for implementing and operating a hosting platform and helping apps integrate with it.

## Profile

An OSCAL-based document that defines a baseline by selecting [controls](#control) from [catalogs](#catalog) or other profiles. It can also tailor the selected controls.

## Residual risk

The risk that remains after a control has been implemented.

## Risk

The potential for harm, measured by its likelihood and impact.

## Risk acceptance

The decision to accept risk without taking further action to reduce it.

## Risk avoidance

The decision to eliminate risk by removing its source. For example, a tenant can avoid the risk associated with a vulnerable feature by removing the feature.

## Risk reduction

The decision to reduce the likelihood or impact of risk by implementing a control. For example, a tenant can reduce the risk of unauthorized access by requiring multi-factor authentication.

## Risk transference

The decision to transfer the impact of risk to another entity. For example, a tenant can transfer some of the risk introduced by database server maintenance to a Cloud Service Provider by using a Platform as a Service (PaaS) offering that includes server patching.

## Scanner

A tool that applies rules to a tenant’s app and reports findings. A scanner can use [context](#context) to determine which findings a hosting platform’s controls address.

## Security team

The people responsible for protecting a hosting platform and deciding whether an app may be deployed to it.

## Suppression

An instruction that tells a scanner to ignore a finding because an implemented control mitigates the associated risk.

## System security plan

The document that defines a hosting platform’s security requirements and describes how the [platform team](#platform-team) meets them.

## Tenant

The people responsible for a specific app deployed on a hosting platform.

## Threat

A circumstance or event that can harm a hosting platform, the apps deployed on it, or the data they contain. A threat can cause harm by exploiting a vulnerability.

## TUI

Terminal User Interface. An interactive, text-based interface that runs in a terminal.

## Vulnerability

A weakness, such as a design flaw, misconfiguration, or exposure, that a threat can exploit to cause harm to a hosting platform, its apps, or their data. A scanner can report a finding that identifies a vulnerability.
