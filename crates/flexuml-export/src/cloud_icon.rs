use base64::{engine::general_purpose::STANDARD, Engine};
use resvg::usvg;

const MAX_ICON_BYTES: usize = 96 * 1024;

/// Converts a standalone SVG to portable artwork. Embedded and external
/// images are ignored so a diagram cannot pull in files at render time.
pub fn encode_cloud_icon(svg: &[u8]) -> Option<String> {
    if svg.len() > MAX_ICON_BYTES {
        return None;
    }
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(std::str::from_utf8(svg).ok()?, &options).ok()?;
    if tree.root().children().is_empty() {
        return None;
    }
    let svg = tree.to_string(&usvg::WriteOptions::default());
    (svg.len() <= MAX_ICON_BYTES).then(|| STANDARD.encode(svg))
}

pub(crate) fn checked_cloud_icon(encoded: &str) -> Option<String> {
    if encoded.len() > MAX_ICON_BYTES.div_ceil(3) * 4 {
        return None;
    }
    encode_cloud_icon(&STANDARD.decode(encoded).ok()?)
}
