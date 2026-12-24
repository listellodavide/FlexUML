# Cloud Architecture

## Purpose

Let users draw and publish cloud architecture diagrams with recognizable service icons and editable infrastructure boundaries.

## ADDED Requirements

### Requirement: Place service icons from the catalog
The Cloud Architecture editor SHALL provide searchable AWS, Azure, and generic SVG icons. A selected icon SHALL create a connectable service card with an editable label.

#### Scenario: Drop a service at the current zoom
- **WHEN** a user searches for SQS and drops the result onto a free spot on a zoomed canvas
- **THEN** the service card appears near the drop point and can be selected, labeled, connected, and removed with undo

### Requirement: Arrange boundaries and labels
Cloud Architecture diagrams SHALL support nested, labeled boundaries and standalone editable text.

#### Scenario: Move a region
- **WHEN** a user moves a region boundary containing a network boundary and service cards
- **THEN** the descendants move with the region and attached connectors stay connected

### Requirement: Edit connector appearance and routes
Cloud Architecture connectors SHALL support labels, solid and dashed lines, and manual waypoints across boundaries.

#### Scenario: Add an event flow
- **WHEN** a user connects nodes across cloud boundaries and sets a dashed line, label, and waypoint
- **THEN** the editor shows the specified appearance and route

### Requirement: Preserve cloud diagrams in saved files and visual exports
FlexUML SHALL preserve cloud diagram data when saving and reopening Markdown, and render service artwork, boundaries, text, and connector styles in SVG and PNG exports without network access.

#### Scenario: Publish a saved diagram
- **WHEN** a user reopens a saved cloud diagram and exports it to SVG and PNG
- **THEN** both formats retain the diagram's labels, artwork, layout, and connector routes

#### Scenario: Open a document with an unavailable icon
- **WHEN** a saved service card references an unavailable icon
- **THEN** the card renders with a generic icon and retains its saved icon identifier and connections
