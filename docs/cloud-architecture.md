# Cloud Architecture

Create a Cloud Architecture diagram from the welcome screen. Search **Architecture icons** in the element palette and click an icon or drag it to the canvas. The resulting service card has an editable name and can be connected to other elements. The bundled AWS and Azure entries use service names and original FlexUML glyphs.

Use **Group / cluster** for regions, networks, and other boundaries. Set an element’s **Boundary** in the inspector to nest it. Use **Text label** for standalone text. The relationship inspector offers solid and dashed lines. Drag a selected connector’s handles to edit its path.

Save the diagram as FlexUML Markdown to preserve icon identifiers and layout. SVG and PNG exports include the bundled artwork and work offline.

## Import from draw.io

Choose **Import diagram**, then select a `.drawio` file or a PNG exported by draw.io with editable diagram data. Select the page to open if the report lists multiple pages. FlexUML opens it as an unsaved Cloud Architecture diagram. It keeps supported groups, positions, relationships, and explicit waypoints. Recognized service card parts are combined into editable cards.

Unsupported custom artwork uses a generic icon. Typography, connector anchors, and unsupported style details use FlexUML defaults. The importer reports substitutions before you open the converted diagram. A flattened PNG does not contain editable source.

The CLI supports the same import. Use `--out-dir` for files with multiple pages.

```sh
flexuml import architecture.drawio.png -o architecture.flexuml.md
flexuml export architecture.flexuml.md --format svg -o architecture.svg
```

## Azure icon library

Choose **Azure** in the **Cloud provider** selector. The service catalog can be searched by product name or category. To add official artwork, download Microsoft's [Azure Architecture Icons ZIP](https://learn.microsoft.com/azure/architecture/icons/), then choose **Import ZIP…** for the archive or **Import icon folder…** for the extracted folder. FlexUML scans its subfolders and builds the icon library from the SVG filenames and category folders. FlexUML stores the library locally for future sessions.

Services without matching artwork have a generic glyph. All usable SVGs in the ZIP are also searchable by their filename-derived names and categories. When you place an imported icon, its artwork is saved with the service card so the diagram can be opened or exported on another machine.

Use **Open an Azure starter…** for an editable event processing, web application, or hub-and-spoke network example. Importing the icon pack first lets the starters pick up matching artwork.
