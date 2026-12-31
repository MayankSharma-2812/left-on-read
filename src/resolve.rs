use crate::Files;
use std::collections::BTreeMap;
use tree_sitter::Node;
pub type Constants = BTreeMap<(String, String), String>;
pub fn children(n: Node) -> Vec<Node> {
    n.named_children(&mut n.walk())
        .filter(|x| x.kind() != "comment")
        .collect()
}
pub fn walk(n: Node, f: &mut impl FnMut(Node)) {
    f(n);
    for child in children(n) {
        walk(child, f)
    }
}
pub fn source<'a>(n: Node, s: &'a str) -> &'a str {
    &s[n.byte_range()]
}
pub fn unquote(s: &str) -> &str {
    s.trim_matches(['\'', '"', '`'])
}
pub fn relative(file: &str, module: &str, files: &Files) -> Option<String> {
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    for p in module.split('/') {
        match p {
            "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(p),
        }
    }
    let stem = parts.join("/");
    [
        "",
        ".ts",
        ".tsx",
        ".js",
        ".jsx",
        ".py",
        "/index.ts",
        "/index.js",
    ]
    .iter()
    .map(|e| format!("{stem}{e}"))
    .find(|p| files.contains_key(p))
}
pub fn value(n: Node, s: &str, file: &str, constants: &Constants) -> Option<String> {
    let raw = source(n, s);
    let nodes = children(n);
    match n.kind() {
        "string" | "template_string" => {
            let mut out = String::new();
            for c in nodes {
                match c.kind() {
                    "string_fragment" | "string_content" => out.push_str(source(c, s)),
                    "escape_sequence" => out.push_str(
                        &serde_json::from_str::<String>(&format!("\"{}\"", source(c, s)))
                            .unwrap_or_else(|_| source(c, s).to_string()),
                    ),
                    "interpolation" | "template_substitution" => out.push_str(
                        &c.named_child(0)
                            .and_then(|x| value(x, s, file, constants))
                            .unwrap_or_else(|| "{}".into()),
                    ),
                    _ => {}
                }
            }
            Some(out)
        }
        "binary_expression" | "binary_operator"
            if nodes.len() == 2 && s[nodes[0].end_byte()..nodes[1].start_byte()].trim() == "+" =>
        {
            Some(value(nodes[0], s, file, constants)? + &value(nodes[1], s, file, constants)?)
        }
        "as_expression" | "parenthesized_expression" | "satisfies_expression" => {
            value(*nodes.first()?, s, file, constants)
        }
        _ => constants.get(&(file.into(), raw.into())).cloned(),
    }
}
