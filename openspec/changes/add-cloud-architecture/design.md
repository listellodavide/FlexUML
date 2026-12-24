# Design

## Context

The desktop palette calls the same element creation path for clicks and drops. Diagram kinds and their allowed elements come from the Rust catalog. Element and relationship properties already pass through the DTOs and Markdown codec. The desktop editor and Rust exporter render independently, and PNG export rasterizes the Rust SVG.

## Goals / Non-Goals

**Goals** include portable Markdown, one source of bundled icon artwork, and editable import that respects the original layout.

**Non-goals** include draw.io export, pixel-identical rendering of arbitrary draw.io styles, and a user-uploaded SVG library. The import report describes visual substitutions.

## Decisions

1. **Register a Cloud Architecture kind.** Give the kind service cards, boundaries, text, and flow connectors. Putting every cloud shape in C4 would extend the meaning of its existing element types and validation rules. Reuse shared model fields for position, size, parent, labels, and waypoints. Save icon IDs and supported style options in existing properties.
2. **Bundle artwork and metadata together.** Give each icon a stable ID, category, display label, and search aliases. Use the same vetted SVG assets in the desktop and Rust rendering paths, with local assets packaged for export. Prefer self-contained vector content supported by both renderers. Loading provider URLs at runtime would make export and lookup depend on connectivity. Confirm redistribution terms for each asset before bundling it and record provenance.
3. **Reuse desktop canvas interactions.** Pass the icon ID along with the element kind through palette placement and record the full change in the existing undo path. Use parent links for containment and reuse existing layout and routing hooks. Preserve explicit routes when opening or importing a document. Give the Rust exporter the same geometry and style defaults as the editor. Emit readable service and flow labels in text exports.
4. **Decode draw.io in the import adapter.** Accept direct XML, compressed page data where present, and PNG metadata containing source. Use bounded parsing and decompression. Resolve child geometry into FlexUML canvas coordinates, group known card fragments, and map each input terminal to its retained element before constructing edges. Translate recognized stencil IDs and image paths through the bundled catalog. Use plain text for imported labels, and resolve unsupported art to local placeholders. Parsing draw.io CSS or rendering arbitrary embedded markup in the editor would couple import to draw.io internals and introduce active content.
5. **Keep source placement during import.** Feed the editor an unsaved document and an import report through the existing import flow. The current Mermaid flow lays out parsed diagrams. Cloud import needs an explicit preserve-layout path because source coordinates and routes are already present.

## Risks / Trade-offs

- Draw.io connector anchors can refer to child fragments. Remap endpoints after collapsing each service card and verify the full connector count on the acceptance diagram.
- Browser SVG and Rust SVG can diverge. Verify both renderers against the same icon IDs and run PNG rasterization on the same fixtures.
- Draw.io markup and metadata can contain oversized content, external references, and HTML labels. Bound decoded sizes, parse local data, and extract text from labels without executing markup.
- A connector without a node at one end may need an editable endpoint representation. Check the source fixture and preserve its visible route and endpoint when mapping it.
- Keep the blog file available for local acceptance. Use a small synthetic fixture for automated checks so the repository does not need the blog artwork or its embedded custom stencils.

## Migration Plan

Existing diagram kinds and Markdown files use their current schema. New Cloud Architecture documents use a new kind, so opening them requires a FlexUML version that recognizes it. Keep the draw.io source intact during import and save the resulting Markdown to a separate file.
