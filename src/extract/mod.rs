mod python;
mod typescript;
use crate::{Files, Record, Snapshot, resolve::*, surfaces};
use rayon::prelude::*;
use std::collections::BTreeMap;
use tree_sitter::{Node, Parser};

type Bindings = BTreeMap<String, String>;
fn imports(n: Node, s: &str, bindings: &mut Bindings) {
    let raw = source(n, s);
    if n.kind() == "import_statement" && raw.contains(" from ") {
        let Some(module) = n.child_by_field_name("source") else {
            return;
        };
        let offset = module.start_byte() - n.start_byte();
        let module = unquote(source(module, s));
        for item in raw[6..offset]
            .trim()
            .trim_end_matches("from")
            .replace(['{', '}'], "")
            .split(',')
        {
            let mut words = item.split_whitespace();
            if let Some(name) = words.next() {
                let local = words.last().unwrap_or(name);
                bindings.insert(local.into(), format!("{module}#{name}"));
            }
        }
    } else if matches!(n.kind(), "import_statement" | "import_from_statement") {
        let (module, items) = raw
            .trim_start_matches("from ")
            .split_once(" import ")
            .unwrap_or(("", raw.trim_start_matches("import ")));
        for item in items.split(',') {
            let mut words = item.split_whitespace();
            if let Some(name) = words.next() {
                bindings.insert(
                    words.last().unwrap_or(name).into(),
                    format!("{}#{name}", if module.is_empty() { name } else { module }),
                );
            }
        }
    }
}
fn bindings(root: Node, s: &str) -> Bindings {
    let mut map = Bindings::new();
    walk(root, &mut |n| match n.kind() {
        "import_statement" | "import_from_statement" => imports(n, s, &mut map),
        "variable_declarator" | "assignment" | "assignment_expression" => {
            let Some(left) = n
                .child_by_field_name("name")
                .or_else(|| n.child_by_field_name("left"))
            else {
                return;
            };
            let Some(right) = n
                .child_by_field_name("value")
                .or_else(|| n.child_by_field_name("right"))
            else {
                return;
            };
            let rhs = source(right, s).trim_start_matches("new ");
            let lhs = source(left, s);
            if let Some(req) = rhs
                .strip_prefix("require(")
                .and_then(|r| r.split(')').next())
            {
                for key in lhs.trim_matches(['{', '}']).split(',') {
                    map.insert(
                        key.trim().into(),
                        format!("{}#{}", unquote(req), key.trim()),
                    );
                }
            } else {
                let factory = rhs.split('(').next().unwrap_or_default();
                let root = factory.split('.').next().unwrap_or_default();
                if let Some(origin) = map.get(root).cloned() {
                    map.insert(lhs.into(), format!("{origin}.{factory}"));
                }
            }
        }
        "typed_parameter" => {
            if let Some((id, ty)) = source(n, s).split_once(':')
                && let Some(origin) = map.get(ty.trim()).cloned()
            {
                map.insert(id.trim().into(), origin);
            }
        }
        _ => {}
    });
    map
}
fn collect(file: &str, s: &str, node: Node, constants: &mut Constants) {
    let k = match node.kind() {
        "variable_declarator" => "name",
        "assignment" => "left",
        "pair" => "key",
        _ => return,
    };
    let Some(id) = node.child_by_field_name(k) else {
        return;
    };
    let Some(expr) = node.child_by_field_name(if k == "left" { "right" } else { "value" }) else {
        return;
    };
    let mut key = unquote(source(id, s)).to_string();
    if k == "key" {
        let Some(owner) = node
            .parent()
            .and_then(|o| o.parent())
            .and_then(|p| p.child_by_field_name("name"))
        else {
            return;
        };
        key = format!("{}.{key}", source(owner, s));
    }
    if let Some(val) = value(expr, s, file, constants) {
        constants.insert((file.into(), key), val);
    }
}
pub fn scan(files: &Files) -> Snapshot {
    let mut result = Snapshot::default();
    let parsed: Vec<_> = files
        .par_iter()
        .filter(|(f, _)| *f != ".leftonreadignore")
        .map(|(f, s)| {
            let mut parser = Parser::new();
            let lang = if f.ends_with(".py") {
                python::language()
            } else {
                typescript::language(f)
            };
            parser.set_language(&lang).expect("compatible grammar");
            let tree = parser.parse(s, None).unwrap();
            (f, s, bindings(tree.root_node(), s), tree)
        })
        .collect();
    let mut constants = Constants::new();
    for (f, s, _, tree) in &parsed {
        if tree.root_node().has_error() {
            result
                .warnings
                .push(format!("Parse error in {f}. Review reads manually."));
        }
        walk(tree.root_node(), &mut |node| {
            collect(f, s, node, &mut constants)
        });
    }
    for (f, s, imports, tree) in &parsed {
        for (local, binding) in imports {
            if let Some((module, key)) = binding.split_once('#')
                && module.starts_with('.')
                && let Some(path) = relative(f, module, files)
            {
                let values: Vec<_> = constants
                    .iter()
                    .filter(|((p, k), _)| {
                        *p == path && (k == key || k.starts_with(&format!("{key}.")) || key == "*")
                    })
                    .map(|((_, k), v)| {
                        (
                            if key == "*" {
                                format!("{local}.{k}")
                            } else {
                                k.replacen(key, local, 1)
                            },
                            v.clone(),
                        )
                    })
                    .collect();
                for (k, v) in values {
                    constants.insert((f.to_string(), k), v);
                }
            }
        }
        walk(tree.root_node(), &mut |node| {
            collect(f, s, node, &mut constants)
        });
    }
    for (file, s, map, tree) in parsed {
        walk(tree.root_node(), &mut |node| {
            for hit in surfaces::hits(node, s, &map) {
                let property = hit.prefix == ".";
                let name = if property {
                    Some(source(hit.key, s).into())
                } else {
                    value(hit.key, s, file, &constants)
                };
                let confidence = match name.as_deref() {
                    None => "dynamic",
                    Some(k) if k.contains("{}") => "pattern",
                    _ => "exact",
                };
                result.records.push(Record {
                    file: file.clone(),
                    line: node.start_position().row + 1,
                    surface: hit.surface.into(),
                    operation: hit.op.into(),
                    name: format!(
                        "{}{}",
                        if property { "" } else { &hit.prefix },
                        name.unwrap_or_else(|| source(hit.key, s).into())
                    ),
                    confidence: confidence.into(),
                    ttl: hit.ttl,
                })
            }
        });
    }
    result.records.sort();
    result
}
