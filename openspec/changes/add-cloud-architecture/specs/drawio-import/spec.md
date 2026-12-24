# Draw.io Import

## Purpose

Bring existing draw.io cloud diagrams into FlexUML as editable documents while retaining their layout and connections.

## ADDED Requirements

### Requirement: Read editable draw.io source
FlexUML SHALL read draw.io files and PNGs containing editable draw.io source. If a file has multiple supported pages, the user SHALL be able to select a page to open.

#### Scenario: Open a draw.io PNG
- **WHEN** a user imports a PNG with valid embedded draw.io source
- **THEN** the resulting unsaved Cloud Architecture diagram contains editable elements and connectors

#### Scenario: Open a flattened PNG
- **WHEN** a user imports a PNG without embedded draw.io source or with malformed source
- **THEN** FlexUML explains why it cannot import the file and keeps the open document intact

### Requirement: Preserve supported diagram structure
Import SHALL preserve supported service labels, nested boundaries, placement, and connector endpoints and explicit waypoints. Recognized service-card parts SHALL become a single editable service card.

#### Scenario: Import the multi-cloud acceptance diagram
- **WHEN** the blog's Event Driven Architecture in Multicloud draw.io PNG is imported
- **THEN** the AWS and Azure boundaries, supported service cards, standalone labels, and 20 connector relationships are retained
- **AND** the first render preserves the source layout without automatic rearrangement

### Requirement: Report unsupported visual details
FlexUML SHALL report unsupported artwork and styling. When a connected shape needs a visual substitution, the substitute SHALL preserve its position, label, and connections.

#### Scenario: Encounter an unsupported stencil
- **WHEN** a connector attaches to a shape whose stencil cannot be rendered
- **THEN** the shape remains editable with fallback artwork and the import report identifies the substitution
