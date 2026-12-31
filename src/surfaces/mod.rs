use crate::resolve::*;
use std::collections::BTreeMap;
use tree_sitter::Node;
mod cookies;
mod events;
mod redis;
mod storage;
pub struct Hit<'a> {
    pub surface: &'static str,
    pub op: &'static str,
    pub key: Node<'a>,
    pub prefix: String,
    pub ttl: bool,
}
fn hit<'a>(surface: &'static str, op: &'static str, key: Node<'a>) -> Hit<'a> {
    Hit {
        surface,
        op,
        key,
        prefix: String::new(),
        ttl: false,
    }
}
struct Call<'a> {
    receiver: &'a str,
    method: &'a str,
    origin: &'a str,
    args: Vec<Node<'a>>,
    s: &'a str,
}
impl<'a> Call<'a> {
    fn option(&self, name: &str) -> Option<Node<'a>> {
        for &a in &self.args {
            if a.kind() == "keyword_argument"
                && a.child_by_field_name("name")
                    .is_some_and(|k| source(k, self.s) == name)
            {
                return a.child_by_field_name("value");
            }
            if matches!(a.kind(), "object" | "dictionary") {
                for pair in children(a) {
                    if pair
                        .child_by_field_name("key")
                        .is_some_and(|k| unquote(source(k, self.s)) == name)
                    {
                        return pair.child_by_field_name("value");
                    }
                    if source(pair, self.s) == name {
                        return Some(pair);
                    }
                }
            }
        }
        None
    }
    fn from(&self, package: &str) -> bool {
        self.origin.split('#').next() == Some(package)
    }
}
pub fn hits<'a>(node: Node<'a>, s: &'a str, map: &'a BTreeMap<String, String>) -> Vec<Hit<'a>> {
    let field = |key| {
        node.child_by_field_name(key)
            .map(|n| source(n, s))
            .unwrap_or_default()
    };
    if matches!(
        node.kind(),
        "subscript" | "subscript_expression" | "member_expression" | "attribute"
    ) {
        let object = field("object");
        let target = if object.is_empty() {
            field("value")
        } else {
            object
        };
        let key = node
            .child_by_field_name("index")
            .or_else(|| node.child_by_field_name("subscript"))
            .or_else(|| node.child_by_field_name("property"));
        if let Some(key) = key {
            let parent = node.parent();
            if parent.is_some_and(|p| p.child_by_field_name("function") == Some(node)) {
                return vec![];
            }
            let op = match parent {
                Some(p) if p.child_by_field_name("left") == Some(node) => "write",
                Some(p) if source(p, s).starts_with("delete ") => "delete",
                _ => "read",
            };
            let surface = match target {
                "localStorage" | "window.localStorage" => "localStorage",
                "sessionStorage" | "window.sessionStorage" => "sessionStorage",
                "req.cookies" | "request.cookies" | "req.signedCookies" => "cookie",
                _ => return vec![],
            };
            let mut item = hit(surface, op, key);
            if node.kind() == "member_expression" {
                item.prefix = ".".into()
            }
            return vec![item];
        }
    }
    if !matches!(node.kind(), "call_expression" | "call" | "new_expression") {
        return vec![];
    }
    let Some(args) = node.child_by_field_name("arguments") else {
        return vec![];
    };
    let func = if node.kind() == "new_expression" {
        field("constructor")
    } else {
        field("function")
    };
    let (receiver, method) = func.rsplit_once('.').unwrap_or(("", func));
    let root = func.split('.').next().unwrap_or_default();
    let origin = map.get(root).map(String::as_str).unwrap_or("");
    let call = Call {
        receiver,
        method,
        origin,
        args: children(args),
        s,
    };
    storage::detect(&call)
        .or_else(|| cookies::detect(&call))
        .or_else(|| redis::detect(&call))
        .or_else(|| events::detect(&call))
        .unwrap_or_default()
}
