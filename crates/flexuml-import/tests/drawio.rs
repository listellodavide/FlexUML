use std::io::Write;

use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::{write::DeflateEncoder, Compression};
use flexuml_import::drawio::import_drawio;

const MODEL: &str = r#"<mxGraphModel><root>
  <mxCell id="0"/><mxCell id="1" parent="0"/>
  <mxCell id="region" value="AWS" vertex="1" parent="1">
    <mxGeometry x="100" y="50" width="600" height="340"/>
  </mxCell>
  <mxCell id="queue" value="Order queue" vertex="1" parent="region">
    <mxGeometry x="40" y="70" width="120" height="90"/>
  </mxCell>
  <mxCell id="icon" vertex="1" parent="queue" style="part=1;resIcon=mxgraph.aws4.sqs">
    <mxGeometry x="0" y="0" width="32" height="32"/>
  </mxCell>
  <mxCell id="consumer" value="Order consumer" vertex="1" parent="1" style="shape=stencil(unsupported)">
    <mxGeometry x="760" y="160" width="160" height="100"/>
  </mxCell>
  <mxCell id="flow" value="Order events" edge="1" source="icon" target="consumer" parent="region" style="dashed=1">
    <mxGeometry relative="1"><Array as="points"><mxPoint x="550" y="150"/></Array></mxGeometry>
  </mxCell>
</root></mxGraphModel>"#;

fn encode_uri(text: &str) -> String {
    text.bytes().map(|byte| format!("%{byte:02X}")).collect()
}

#[test]
fn imports_xml_cards_and_routes() {
    let report = import_drawio(MODEL.as_bytes(), "Orders").unwrap();
    let diagram = &report.diagrams[0].diagram;
    assert_eq!(diagram.elements.len(), 3);
    let queue = &diagram.elements[1];
    assert_eq!(queue.props["icon"], "aws-sqs");
    assert_eq!(
        queue.parent.as_deref(),
        Some(diagram.elements[0].id.as_str())
    );
    assert_eq!((queue.x, queue.y), (140.0, 120.0));
    let flow = &diagram.relationships[0];
    assert_eq!(flow.from, queue.id);
    assert_eq!(flow.to, diagram.elements[2].id);
    assert_eq!(flow.props["style"], "dashed");
    assert_eq!((flow.waypoints[0].x, flow.waypoints[0].y), (650.0, 200.0));
    assert!(report
        .issues
        .iter()
        .any(|issue| !issue.fatal && issue.message.contains("Order consumer")));
}

#[test]
fn reads_direct_and_compressed_pages() {
    let mut deflate = DeflateEncoder::new(Vec::new(), Compression::default());
    deflate.write_all(encode_uri(MODEL).as_bytes()).unwrap();
    let encoded = STANDARD.encode(deflate.finish().unwrap());
    let xml = format!(
        r#"<mxfile><diagram name="Direct">{MODEL}</diagram><diagram name="Compressed">{encoded}</diagram></mxfile>"#
    );
    let report = import_drawio(xml.as_bytes(), "Orders").unwrap();
    assert_eq!(report.diagrams.len(), 2);
    assert_eq!(report.diagrams[0].diagram, report.diagrams[1].diagram);
    assert_ne!(report.diagrams[0].label, report.diagrams[1].label);
}

#[test]
fn reads_png_source_and_reports_missing_or_invalid_source() {
    let signature = b"\x89PNG\r\n\x1a\n";
    let mut png = signature.to_vec();
    let data = format!("mxfile\0{}", encode_uri(MODEL));
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    png.extend_from_slice(b"tEXt");
    png.extend_from_slice(data.as_bytes());
    png.extend_from_slice(&0_u32.to_be_bytes());
    assert_eq!(import_drawio(&png, "Orders").unwrap().diagrams.len(), 1);
    assert!(import_drawio(signature, "Orders")
        .unwrap_err()
        .contains("no embedded"));
    assert!(import_drawio(b"<mxfile>", "Orders")
        .unwrap_err()
        .contains("Invalid draw.io XML"));
}
