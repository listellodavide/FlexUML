# Proposal

## Why

FlexUML can draw C4 and UML deployment diagrams, but its palette lacks the cloud service icons and icon cards used in the blog’s event-driven AWS and Azure diagram. The original draw.io PNG also contains an editable source graph that could be migrated into FlexUML.

## What Changes

- Add a Cloud Architecture diagram type with a searchable SVG catalog, service cards, nested boundaries, and standalone labels.
- Support labeled connectors with editable routes, including solid and dashed lines.
- Save cloud diagrams as FlexUML Markdown and render their artwork in SVG and PNG exports.
- Import editable draw.io XML, including XML embedded in draw.io PNGs. Preserve the supported diagram structure and report artwork or styles that require substitution.

## Capabilities

### New Capabilities

- `cloud-architecture` covers authoring, saving, and exporting cloud diagrams.
- `drawio-import` covers editable migration from draw.io files and PNGs with embedded source.

### Modified Capabilities

## Impact

The domain catalog, Markdown round-trip, desktop palette and canvas, shared artwork, Rust exporters, importer, and CLI catalog need updates. The first acceptance case is the blog’s Event Driven Architecture in Multicloud diagram.
