use base64::{engine::general_purpose::STANDARD as B64, Engine};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

/// C14N exc simplificada para el `Timestamp` del token SOAP (caso SAT).
pub fn canonicalize(xml_fragment: &str) -> String {
    let mut result = xml_fragment.to_string();
    if let Ok(re) = Regex::new(r"(?i)<\?xml[^?]*\?>\s*") {
        result = re.replace_all(&result, "").to_string();
    }
    result = result.replace("\r\n", "\n").replace('\r', "\n");
    let tag_re = Regex::new(r#"<([a-zA-Z][^\s/>]*)((?:\s+[^>]*)?)(\s*/?)>"#).unwrap();
    let mut out = String::new();
    let mut last = 0;
    for cap in tag_re.captures_iter(&result) {
        let m = cap.get(0).unwrap();
        out.push_str(&result[last..m.start()]);
        let tag_name = cap.get(1).unwrap().as_str();
        let attrs_str = cap.get(2).map(|g| g.as_str()).unwrap_or("");
        let self_close = cap.get(3).map(|g| g.as_str()).unwrap_or("");
        if attrs_str.trim().is_empty() {
            out.push_str(&format!("<{tag_name}{self_close}>"));
        } else {
            let attrs = parse_attributes(attrs_str);
            let mut names: Vec<_> = attrs.keys().collect();
            names.sort();
            let sorted: Vec<String> = names
                .into_iter()
                .map(|n| format!(r#"{}="{}""#, n, attrs.get(n).unwrap()))
                .collect();
            out.push_str(&format!(
                "<{tag_name} {}{self_close}>",
                sorted.join(" ")
            ));
        }
        last = m.end();
    }
    out.push_str(&result[last..]);
    out
}

fn parse_attributes(attrs_str: &str) -> std::collections::BTreeMap<String, String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"([a-zA-Z_:][\w:.-]*)=["']([^"']*)["']"#).expect("attr regex")
    });
    let mut map = std::collections::BTreeMap::new();
    for cap in re.captures_iter(attrs_str) {
        map.insert(
            cap.get(1).unwrap().as_str().to_string(),
            cap.get(2).unwrap().as_str().to_string(),
        );
    }
    map
}

pub fn sha256_digest(data: &str) -> String {
    let hash = Sha256::digest(data.as_bytes());
    B64.encode(hash)
}
