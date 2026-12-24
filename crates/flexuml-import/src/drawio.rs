//! Convert editable diagrams.net pages to Cloud Architecture diagrams.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::read::{DeflateDecoder, ZlibDecoder};
use flexuml_application::{ImportIssue, ImportReport, ImportedDiagram};
use flexuml_domain::{Diagram, DiagramKind, Element, Point, Relationship};
use roxmltree::{Document, Node, ParsingOptions};

pub const MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
const MAX_XML_BYTES: usize = 8 * 1024 * 1024;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

pub fn is_drawio_path(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    path.ends_with(".drawio") || path.ends_with(".png")
}

pub fn import_drawio_file(path: &std::path::Path) -> Result<ImportReport, String> {
    let file = std::fs::File::open(path)
        .map_err(|error| format!("Cannot open {}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let title = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Cloud diagram");
    import_drawio(&bytes, title.trim_end_matches(".drawio"))
}

pub fn import_drawio(input: &[u8], title: &str) -> Result<ImportReport, String> {
    if input.len() > MAX_FILE_BYTES {
        return Err("The draw.io file is too large".into());
    }
    let xml = if input.starts_with(PNG) {
        png_xml(input)?
    } else {
        String::from_utf8(input.to_vec()).map_err(|_| "The draw.io source must be UTF-8")?
    };
    let document = parse_xml(&xml)?;
    let root = document.root_element();
    let mut report = ImportReport::default();
    match root.tag_name().name() {
        "mxGraphModel" => append_page(root, title, title, &mut report),
        "mxfile" => {
            for (index, page) in root
                .children()
                .filter(|n| n.has_tag_name("diagram"))
                .enumerate()
            {
                let name = page.attribute("name").unwrap_or(title);
                let label = format!("{title} / {name}");
                if let Some(model) = page.children().find(|n| n.has_tag_name("mxGraphModel")) {
                    append_page(model, &label, title, &mut report);
                } else {
                    let result = decode_page(page.text().unwrap_or_default()).and_then(|xml| {
                        let document = parse_xml(&xml)?;
                        append_page(document.root_element(), &label, title, &mut report);
                        Ok(())
                    });
                    if let Err(message) = result {
                        report.issues.push(ImportIssue {
                            block: label,
                            line: index + 1,
                            message,
                            fatal: true,
                        });
                    }
                }
            }
        }
        _ => return Err("Expected draw.io mxfile or mxGraphModel source".into()),
    }
    if report.diagrams.is_empty() && report.issues.is_empty() {
        return Err("No editable draw.io pages found".into());
    }
    Ok(report)
}

fn parse_xml(xml: &str) -> Result<Document<'_>, String> {
    if xml.len() > MAX_XML_BYTES {
        return Err("The decoded draw.io source is too large".into());
    }
    Document::parse_with_options(
        xml.trim_start_matches('\u{feff}'),
        ParsingOptions {
            nodes_limit: 100_000,
            ..ParsingOptions::default()
        },
    )
    .map_err(|error| format!("Invalid draw.io XML: {error}"))
}

fn bounded_decode(reader: impl Read) -> Result<Vec<u8>, String> {
    let mut decoded = Vec::new();
    reader
        .take(MAX_XML_BYTES as u64 + 1)
        .read_to_end(&mut decoded)
        .map_err(|error| format!("Invalid compressed draw.io source: {error}"))?;
    if decoded.len() > MAX_XML_BYTES {
        return Err("The decoded draw.io source is too large".into());
    }
    Ok(decoded)
}

fn percent_decode(text: &[u8]) -> Result<String, String> {
    let mut decoded = Vec::with_capacity(text.len());
    let mut cursor = 0;
    while cursor < text.len() {
        if text[cursor] == b'%' {
            let pair = text
                .get(cursor + 1..cursor + 3)
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                .ok_or("Malformed percent-encoded draw.io source")?;
            decoded.push(pair);
            cursor += 3;
        } else {
            decoded.push(text[cursor]);
            cursor += 1;
        }
    }
    String::from_utf8(decoded).map_err(|_| "The draw.io source must be UTF-8".into())
}

fn xml_text(bytes: &[u8]) -> Result<String, String> {
    if bytes.starts_with(b"%") {
        percent_decode(bytes)
    } else {
        String::from_utf8(bytes.to_vec()).map_err(|_| "The draw.io source must be UTF-8".into())
    }
}

fn decode_page(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.starts_with(['<', '%']) {
        return xml_text(text.as_bytes());
    }
    let packed = STANDARD
        .decode(text)
        .map_err(|_| "Invalid compressed draw.io page")?;
    xml_text(&bounded_decode(DeflateDecoder::new(packed.as_slice()))?)
}

fn split_nul(input: &[u8]) -> Option<(&[u8], &[u8])> {
    let end = input.iter().position(|byte| *byte == 0)?;
    Some((&input[..end], &input[end + 1..]))
}

fn png_xml(input: &[u8]) -> Result<String, String> {
    let mut chunks = &input[PNG.len()..];
    while let Some(header) = chunks.get(..8) {
        let length = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize;
        let end = 8 + length;
        let data = chunks.get(8..end).ok_or("Truncated draw.io PNG chunk")?;
        chunks = chunks
            .get(end + 4..)
            .ok_or("Truncated draw.io PNG checksum")?;
        let kind = &header[4..];
        if kind == b"IEND" {
            break;
        }
        if !matches!(kind, b"tEXt" | b"zTXt" | b"iTXt") {
            continue;
        }
        let Some((b"mxfile", value)) = split_nul(data) else {
            continue;
        };
        return match kind {
            b"tEXt" => xml_text(value),
            b"zTXt" if value.first() == Some(&0) => {
                xml_text(&bounded_decode(ZlibDecoder::new(&value[1..]))?)
            }
            b"iTXt" if value.len() >= 2 && value[1] == 0 => {
                let (_, translated) =
                    split_nul(&value[2..]).ok_or("Invalid draw.io PNG language tag")?;
                let (_, text) =
                    split_nul(translated).ok_or("Invalid draw.io PNG translated keyword")?;
                match value[0] {
                    0 => xml_text(text),
                    1 => xml_text(&bounded_decode(ZlibDecoder::new(text))?),
                    _ => Err("Invalid draw.io PNG compression flag".into()),
                }
            }
            _ => Err("Unsupported draw.io PNG text encoding".into()),
        };
    }
    Err("This PNG has no embedded editable draw.io source".into())
}

fn issue(report: &mut ImportReport, page: &str, message: impl Into<String>, fatal: bool) {
    report.issues.push(ImportIssue {
        block: page.into(),
        line: 0,
        message: message.into(),
        fatal,
    });
}

fn append_page(model: Node<'_, '_>, page: &str, title: &str, report: &mut ImportReport) {
    match convert_page(model, page, title, report) {
        Ok(diagram) => report.diagrams.push(ImportedDiagram {
            label: page.into(),
            diagram,
            direction: None,
        }),
        Err(message) => issue(report, page, message, true),
    }
}

fn cell_id<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    node.attribute("id")
        .or_else(|| node.parent()?.attribute("id"))
}

fn geom<'a, 'input>(node: Node<'a, 'input>) -> Option<Node<'a, 'input>> {
    node.children()
        .find(|child| child.has_tag_name("mxGeometry"))
}

fn number(node: Node<'_, '_>, key: &str) -> f64 {
    node.attribute(key)
        .and_then(|raw| raw.parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or_default()
}

fn style<'a>(node: Node<'a, '_>, key: &str) -> Option<&'a str> {
    node.attribute("style")?
        .split(';')
        .filter_map(|entry| entry.split_once('='))
        .find_map(|(name, value)| (name == key).then_some(value))
}

fn plain_label(value: &str) -> String {
    let mut text = String::new();
    let mut rest = value;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            break;
        };
        let tag = rest[start + 1..start + end].trim().to_ascii_lowercase();
        if matches!(tag.as_str(), "br" | "br/" | "br /" | "/div" | "/p") {
            text.push(' ');
        }
        rest = &rest[start + end + 1..];
    }
    if !rest.contains('<') {
        text.push_str(rest);
    }
    text.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn label(cell: Node<'_, '_>) -> String {
    plain_label(
        cell.attribute("value")
            .or_else(|| cell.parent()?.attribute("label"))
            .unwrap_or_default(),
    )
}

fn icon(cell: Node<'_, '_>) -> Option<&'static str> {
    let source = style(cell, "resIcon")
        .or_else(|| style(cell, "image"))
        .or_else(|| style(cell, "shape"))?;
    let token = source.rsplit('/').next()?.trim_end_matches(".svg");
    Some(match token.trim_start_matches("mxgraph.aws4.") {
        "api_gateway" => "aws-api-gateway",
        "lambda" => "aws-lambda",
        "dynamodb" => "aws-dynamodb",
        "sns" => "aws-sns",
        "sqs" | "queue" => "aws-sqs",
        "eventbridge" => "aws-eventbridge",
        "s3" => "aws-s3",
        "client" => "client",
        "Event_Hubs" => "azure-event-hubs",
        "Function_Apps" => "azure-functions",
        "Service_Bus" => "azure-service-bus",
        "Azure_Cosmos_DB" => "azure-cosmos-db",
        "Monitor" => "azure-monitor",
        _ => return None,
    })
}

fn origin(nodes: &BTreeMap<&str, Node<'_, '_>>, id: &str, depth: usize) -> Result<Point, String> {
    if depth > 64 {
        return Err(format!(
            "Invalid or too deeply nested draw.io group near {id}"
        ));
    }
    let Some(node) = nodes.get(id).copied() else {
        return Ok(Point::new(0.0, 0.0));
    };
    let parent = match node.attribute("parent") {
        Some(parent) => origin(nodes, parent, depth + 1)?,
        None => Point::new(0.0, 0.0),
    };
    Ok(match geom(node) {
        Some(g) => Point::new(parent.x + number(g, "x"), parent.y + number(g, "y")),
        None => parent,
    })
}

fn convert_page(
    model: Node<'_, '_>,
    page: &str,
    title: &str,
    report: &mut ImportReport,
) -> Result<Diagram, String> {
    let root = model
        .children()
        .find(|node| node.has_tag_name("root"))
        .filter(|_| model.has_tag_name("mxGraphModel"))
        .ok_or("Missing draw.io graph model")?;
    let cells: Vec<_> = root
        .descendants()
        .filter(|node| node.has_tag_name("mxCell"))
        .collect();
    let mut nodes = BTreeMap::new();
    for cell in &cells {
        if let Some(id) = cell_id(*cell) {
            if nodes.insert(id, *cell).is_some() {
                return Err(format!("Duplicate draw.io cell ID {id}"));
            }
        }
    }
    let mut vertices = BTreeMap::new();
    let mut card_icons = BTreeMap::new();
    let mut parts = BTreeMap::new();
    let mut containers = BTreeSet::new();
    for cell in &cells {
        if let Some(id) = cell_id(*cell) {
            if cell.attribute("vertex") != Some("1") || geom(*cell).is_none() {
                continue;
            }
            vertices.insert(id, format!("cell-{}", vertices.len() + 1));
            if let Some(parent) = cell.attribute("parent").filter(|p| {
                nodes
                    .get(p)
                    .is_some_and(|node| node.attribute("vertex") == Some("1"))
            }) {
                containers.insert(parent);
                if style(*cell, "part") == Some("1") {
                    parts.insert(id, parent);
                    if let Some(icon) = icon(*cell) {
                        card_icons.insert(parent, icon);
                    }
                }
            }
        }
    }
    let card_parts: BTreeSet<&str> = parts.values().copied().collect();
    let retained = |id| {
        let ancestor = parts.get(id).copied().unwrap_or(id);
        vertices.get(ancestor).cloned()
    };
    let mut diagram =
        Diagram::new(DiagramKind::CloudArchitecture, title).with_id("imported-drawio");
    let mut substitutions = BTreeSet::new();
    for cell in &cells {
        let Some(id) = cell_id(*cell) else { continue };
        let Some(key) = vertices.get(id).filter(|_| !parts.contains_key(id)) else {
            continue;
        };
        let Some(g) = geom(*cell) else { continue };
        let name = label(*cell);
        let artwork = icon(*cell).or_else(|| card_icons.get(id).copied());
        let styles = cell.attribute("style").unwrap_or_default();
        let marker = name.is_empty() && styles.split(';').any(|entry| entry == "ellipse");
        let kind = if artwork.is_some() {
            "cloud_service"
        } else if marker || styles.split(';').any(|entry| entry == "text") {
            "cloud_label"
        } else if containers.contains(id) && !card_parts.contains(id) {
            "graph_group"
        } else {
            "cloud_service"
        };
        let name = if name.is_empty() && kind == "graph_group" {
            "Group".to_owned()
        } else {
            name
        };
        let point = origin(&nodes, id, 0)?;
        let mut element = Element::new(
            key,
            kind,
            name,
            point.x,
            point.y,
            number(g, "width").max(8.0),
            number(g, "height").max(8.0),
        );
        element.parent = cell.attribute("parent").and_then(retained);
        if let Some(icon_id) = artwork {
            element = element.with_prop("icon", icon_id);
        }
        if kind == "cloud_service" && artwork.is_none() {
            substitutions.insert(if element.name.is_empty() {
                format!("cell {id}")
            } else {
                element.name.clone()
            });
        }
        if marker {
            element = element.with_prop("shape", "dot");
        }
        let color = style(*cell, if marker { "fillColor" } else { "strokeColor" });
        if let Some(color) = color.filter(|color| color.starts_with('#')) {
            element = element.with_color(color);
        }
        diagram.push_element(element);
    }
    for cell in cells
        .iter()
        .filter(|cell| cell.attribute("edge") == Some("1"))
    {
        let Some(g) = geom(*cell) else { continue };
        let offset = origin(&nodes, cell.attribute("parent").unwrap_or_default(), 0)?;
        let mut endpoint = |role: &str, point_role: &str| {
            cell.attribute(role).and_then(retained).or_else(|| {
                let point = g
                    .children()
                    .find(|point| point.attribute("as") == Some(point_role))?;
                let id = format!("endpoint-{}", diagram.elements.len() + 1);
                diagram.push_element(Element::new(
                    &id,
                    "cloud_label",
                    "",
                    offset.x + number(point, "x"),
                    offset.y + number(point, "y"),
                    8.0,
                    8.0,
                ));
                Some(id)
            })
        };
        let from = endpoint("source", "sourcePoint");
        let to = endpoint("target", "targetPoint");
        let (Some(from), Some(to)) = (from, to) else {
            issue(
                report,
                page,
                format!(
                    "Skipped connector {} with a missing endpoint",
                    cell_id(*cell).unwrap_or_default()
                ),
                false,
            );
            continue;
        };
        let style_name = if style(*cell, "dashed") == Some("1") {
            "dashed"
        } else {
            "solid"
        };
        let kind = if style(*cell, "endArrow") == Some("none") {
            "graph_link"
        } else {
            "graph_edge"
        };
        let waypoints = g
            .children()
            .filter(|node| node.attribute("as") == Some("points"))
            .flat_map(|node| {
                node.children()
                    .filter(|point| point.has_tag_name("mxPoint"))
            })
            .map(|point| Point::new(offset.x + number(point, "x"), offset.y + number(point, "y")));
        let mut relationship = Relationship::new(
            format!("flow-{}", diagram.relationships.len() + 1),
            kind,
            from,
            to,
        )
        .with_prop("style", style_name)
        .with_waypoints(waypoints);
        let name = label(*cell);
        if !name.is_empty() {
            relationship = relationship.with_label(name);
        }
        if let Some(color) = style(*cell, "strokeColor").filter(|color| color.starts_with('#')) {
            relationship = relationship.with_color(color);
        }
        diagram.push_relationship(relationship);
    }
    for substitution in substitutions {
        issue(
            report,
            page,
            format!("Used a generic icon for {substitution}"),
            false,
        );
    }
    issue(
        report,
        page,
        "Draw.io typography and custom shape and connector styling use FlexUML defaults",
        false,
    );
    diagram.validate().map_err(|issues| {
        issues
            .iter()
            .map(|issue| format!("{}: {}", issue.path, issue.message))
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    Ok(diagram)
}
