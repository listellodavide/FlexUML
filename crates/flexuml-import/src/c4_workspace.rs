//! Small, tolerant importer for the Structurizr DSL `workspace` form.
use std::collections::HashMap;
use flexuml_domain::{DiagramKind, Element, Relationship};
use crate::common::{clean_text, split_top, unquote, Ids, Line, Outcome, Parse};

pub(crate) fn parse(lines: &[Line]) -> Parse<Outcome> {
    let mut out = Outcome::new(DiagramKind::C4Context);
    let mut ids = Ids::default();
    let mut aliases = HashMap::new();
    let mut parents: Vec<String> = Vec::new();
    let mut in_model = false;
    let mut view_kind = DiagramKind::C4Context;
    for line in lines.iter().skip(1) {
        let t = line.text.trim();
        if t.is_empty() || t.starts_with("//") { continue; }
        if t == "{" { continue; }
        if t == "}" { parents.pop(); continue; }
        if t.starts_with("model") { in_model = true; continue; }
        if t.starts_with("views") { in_model = false; continue; }
        if t.starts_with("systemContext") { view_kind = DiagramKind::C4Context; continue; }
        if t.starts_with("container ") && !in_model { view_kind = DiagramKind::C4Container; continue; }
        if t.starts_with("component ") && !in_model { view_kind = DiagramKind::C4Component; continue; }
        if !in_model { continue; }
        if let Some((lhs, rhs)) = t.split_once("->") {
            let from = lhs.trim();
            let parts = split_top(rhs.trim(), ' ');
            let to = parts.first().map(String::as_str).unwrap_or("").trim();
            let label = parts.get(1).map(|x| clean_text(&unquote(x)));
            let resolve = |name: &str| aliases.get(name).or_else(|| aliases.get(name.rsplit('.').next().unwrap_or(name)));
            if let (Some(a), Some(b)) = (resolve(from), resolve(to)) {
                let mut rel = Relationship::new(ids.fresh("r"), "c4_uses", a, b);
                rel.label = label;
                out.diagram.relationships.push(rel);
            } else { out.warn(line.no, format!("unknown relationship endpoint in `{t}`")); }
            continue;
        }
        let Some((alias, rhs)) = t.split_once('=') else { continue };
        let alias = alias.trim();
        let rhs = rhs.trim();
        let Some(open) = rhs.find(' ') else { continue };
        let keyword = &rhs[..open];
        let args = split_top(rhs[open..].trim(), ' ');
        let name = args.first().map(|x| clean_text(&unquote(x))).unwrap_or_else(|| alias.to_owned());
        let kind = match keyword { "person" => "c4_person", "softwareSystem" => "c4_system", "container" => "c4_container", "component" => "c4_component", _ => continue };
        let id = ids.element(alias);
        let mut el = Element::with_catalog_size(id.clone(), kind, name, 0.0, 0.0);
        if let Some(desc) = args.get(1) { el.text = clean_text(&unquote(desc)); }
        if let Some(tech) = args.get(2) { el.props.insert("technology".into(), clean_text(&unquote(tech))); }
        if let Some(parent) = parents.last() { el.parent = Some(parent.clone()); }
        aliases.insert(alias.to_owned(), id.clone());
        out.diagram.elements.push(el);
        if rhs.ends_with('{') { parents.push(id); }
    }
    out.diagram.kind = view_kind;
    out.title = Some("C4 workspace".into());
    Ok(out)
}
