# State Machines

## Component

A [component](../GLOSSARY.md#component) is absent when it is not recorded in a [mappings file](../GLOSSARY.md#mappings-file). It is present when the file records its identity, details, implemented [controls](../GLOSSARY.md#control), and rule-to-component [mappings](../GLOSSARY.md#mapping).

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> Present: Create component
    Present --> Present: Update component
    Present --> Absent: Delete component
    Present --> Absent: Force-delete component
```

### States

| State   | Meaning                                                |
|---------|--------------------------------------------------------|
| Absent  | The mappings file does not contain the component.      |
| Present | The mappings file contains exactly one named component. |

### Transitions

| Current State | Event                  | Preconditions                                                                                   | Next State | Effects                                                        |
|---------------|------------------------|-------------------------------------------------------------------------------------------------|------------|----------------------------------------------------------------|
| Absent        | Create component       | The name, type, description, and purpose are not empty. No component has the same name.         | Present    | Finch assigns a UUID and creates the component without controls or rule-to-component mappings. |
| Present       | Update component       | At least one field changes. Changed fields are not empty. A changed name remains unique.        | Present    | Finch preserves the UUID, controls, and rule-to-component mappings. |
| Present       | Delete component       | No controls or rule-to-component mappings depend on the component.                              | Absent     | Finch removes the component.                                   |
| Present       | Force-delete component | None.                                                                                           | Absent     | Finch removes the component, its controls, and its rule-to-component mappings. |

### Invariants

* A component name identifies exactly one component in a mappings file.
* Creating or updating a component cannot produce an empty name, type, description, or purpose.
* A rejected event leaves the component and its dependent entries unchanged.

## Control-to-Component Mapping

A control-to-component mapping records that a component supports an implemented control. Its state is relative to one component and one control ID.

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> Present: Add control
    Present --> Absent: Delete control
    Present --> Absent: Force-delete control or component
```

### States

| State   | Meaning                                                        |
|---------|----------------------------------------------------------------|
| Absent  | The component does not list the control ID.                    |
| Present | The component lists the control ID exactly once.               |

### Transitions

| Current State | Event                             | Preconditions                                                        | Next State | Effects                                                          |
|---------------|-----------------------------------|----------------------------------------------------------------------|------------|------------------------------------------------------------------|
| Absent        | Add control                       | The component is present, the control ID is not empty, and the component does not list it. | Present    | Finch adds the control ID to the component.                       |
| Present       | Delete control                    | No rule-to-component mappings on the component cite the control.     | Absent     | Finch removes the control ID from the component.                  |
| Present       | Force-delete control              | The component is present.                                            | Absent     | Finch removes the control ID and every rule-to-component mapping on the component that cites it. |
| Present       | Force-delete containing component | The component is present.                                            | Absent     | Finch removes the component, including the control and its dependent rule-to-component mappings. |

### Invariants

* A component lists a control ID no more than once.
* A rule-to-component mapping can cite only a control listed by its component.
* A rejected event leaves the control-to-component mapping and its dependent entries unchanged.

<a id="mapping"></a>

## Rule-to-Component Mapping

A rule-to-component mapping relates a [scanner](../GLOSSARY.md#scanner) rule to a component whose implemented control mitigates the rule's risk. It identifies the control and includes a [justification](../GLOSSARY.md#justification) and an [expiry](../GLOSSARY.md#expiry).

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> Valid: Add on or before expiry
    Absent --> Expired: Add after expiry
    Valid --> Expired: Date passes expiry
    Valid --> Absent: Delete or cascade
    Expired --> Absent: Delete or cascade
```

### States

| State   | Meaning                                                               |
|---------|-----------------------------------------------------------------------|
| Absent  | The mappings file does not contain the rule-to-component mapping.     |
| Valid   | The evaluation date is on or before the mapping's expiry.             |
| Expired | The evaluation date is after the mapping's expiry.                    |

### Transitions

| Current State | Event                         | Preconditions                                                                                                         | Next State | Effects                                                        |
|---------------|-------------------------------|-----------------------------------------------------------------------------------------------------------------------|------------|----------------------------------------------------------------|
| Absent        | Add mapping before expiry     | The component and cited control are present. The scanner, rule ID, justification, and expiry are valid. The mapping is unique. | Valid      | Finch normalizes the rule ID and records the mapping.          |
| Absent        | Add mapping after expiry      | The component and cited control are present. The scanner, rule ID, justification, and expiry are valid. The mapping is unique. | Expired    | Finch normalizes the rule ID and records the mapping.          |
| Valid         | Evaluate after expiry         | The evaluation date is after the expiry.                                                                              | Expired    | Finch classifies the stored mapping as expired.                |
| Valid         | Delete mapping                | The component, cited control, scanner, and normalized rule ID identify one mapping.                                   | Absent     | Finch removes the mapping.                                     |
| Expired       | Delete mapping                | The component, cited control, scanner, and normalized rule ID identify one mapping.                                   | Absent     | Finch removes the mapping.                                     |
| Valid         | Force-delete parent entry     | The cited control or containing component is force-deleted.                                                           | Absent     | Finch removes the mapping as a dependent entry.                |
| Expired       | Force-delete parent entry     | The cited control or containing component is force-deleted.                                                           | Absent     | Finch removes the mapping as a dependent entry.                |

### Invariants

* Within a component, the scanner name, normalized rule ID, and control ID identify no more than one rule-to-component mapping.
* An expiry uses `YYYY-MM-DD`, and the expiry date itself is valid.
* An expired mapping remains in the mappings file until an event removes it.
* A rejected event leaves the mapping unchanged.

## Mappings File Publication Workflow

A [mappings file version](../GLOSSARY.md#mappings-file-version) is published for one [environment](../GLOSSARY.md#environment) of one [hosting platform](../GLOSSARY.md#hosting-platform). A [security team](../GLOSSARY.md#security-team) manages this workflow outside Finch, typically through a Git repository and tagged commits.

```mermaid
stateDiagram-v2
    [*] --> WorkingCopy: Create or download file
    WorkingCopy --> ProposedChange: Propose change
    ProposedChange --> WorkingCopy: Request revisions
    ProposedChange --> PublishedVersion: Approve and publish
    PublishedVersion --> WorkingCopy: Begin next change
```

### States

| State             | Meaning                                                               |
|-------------------|-----------------------------------------------------------------------|
| Working copy      | A local mappings file contains unpublished work.                      |
| Proposed change   | The security team is reviewing a proposed change.                     |
| Published version | A tagged mappings file version is available for a specific environment. |

### Transitions

| Current State     | Event             | Preconditions                                                                 | Next State       | Effects                                                        |
|-------------------|-------------------|-------------------------------------------------------------------------------|------------------|----------------------------------------------------------------|
| Working copy      | Propose change    | The contributor submits the mappings file changes for security-team review.   | Proposed change  | The external review system records the proposal.               |
| Proposed change   | Request revisions | The security team requires changes before approval.                           | Working copy     | The contributor can revise the proposed changes.               |
| Proposed change   | Approve and publish | The security team approves the change and creates a tagged version.          | Published version | Consumers can retrieve the mappings file version.              |
| Published version | Begin next change | A contributor creates or downloads a working copy of the published version.   | Working copy     | Changes affect the working copy and not the published version. |

### Invariants

* Finch does not store the publication state in the mappings file.
* Publishing a new version does not change an existing tagged version.
* One published mappings file version applies to one environment of one hosting platform.
