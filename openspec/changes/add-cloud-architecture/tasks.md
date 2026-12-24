# Tasks

## 1. Diagram model and icon library

- [x] 1.1 Register the Cloud Architecture kind, valid elements, and flows. Update catalog output and bundled examples. Verify domain validation, CLI catalog output, and a Markdown save and reopen with icon IDs, parents, styles, and waypoints.
- [x] 1.2 Bundle AWS, Azure, and generic assets with stable IDs, aliases, and provenance. Cover the service cards in the acceptance diagram with a service icon or a documented mapping. Verify asset IDs resolve offline in both rendering paths.

## 2. Editor and export

- [x] 2.1 Add catalog search and click and drag placement. Verify a search for SQS, a drop on a zoomed canvas, label editing, connection creation, and undo.
- [x] 2.2 Render service cards, nested boundaries, and standalone labels. Verify that moving a region moves its nested nodes and preserves attached flows. Verify editable labels, dash style, and manual waypoints across boundaries.
- [x] 2.3 Render matching icon, shape, label, and connector styles in SVG and PNG. Verify a missing icon falls back in both renderers and a saved sample exports offline. Verify Mermaid and PlantUML outputs retain readable labels and relationships.

## 3. Editable draw.io import

- [x] 3.1 Decode direct and compressed draw.io pages and PNG-embedded XML. Verify representative encodings, multi-page selection, and diagnostics for malformed source and flattened PNGs.
- [x] 3.2 Map boundary hierarchy, known card fragments, labels, artwork, geometry, and edges into the cloud diagram. Verify explicit waypoints, terminal remapping, and fallback diagnostics using a synthetic fixture.
- [x] 3.3 Add desktop import selection and reporting. Document supported inputs and visual substitutions. Verify opening an imported page preserves source coordinates and that a failed import keeps the active diagram intact.

## 4. Acceptance

- [x] 4.1 Recreate the local multi-cloud diagram with the palette, save and reopen it, and verify SVG and PNG preserve the layout.
- [x] 4.2 Import the local multi-cloud draw.io PNG and verify editable service cards, AWS and Azure boundaries, labels, 20 connectors, preserved placement, and reported substitutions. Save and reopen the imported diagram and inspect SVG and PNG exports.

## Workflow follow-up

- Put implementation and the OpenSpec artifacts on a dedicated GitHub branch. Commit the verified changes and open a PR against main.
