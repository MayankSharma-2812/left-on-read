use super::*;
pub(super) fn detect<'a>(c: &Call<'a>) -> Option<Vec<Hit<'a>>> {
    if c.from("zustand/middleware") && (c.method == "persist" || c.origin.ends_with("#persist")) {
        return Some(vec![hit("zustand", "read", c.option("name")?)]);
    }
    if c.from("redux-persist")
        && (matches!(c.method, "persistReducer" | "persistCombineReducers")
            || c.origin.contains("#persistReducer"))
    {
        let mut item = hit("redux-persist", "read", c.option("key")?);
        item.prefix = c
            .option("keyPrefix")
            .map(|k| unquote(source(k, c.s)))
            .unwrap_or("persist:")
            .into();
        return Some(vec![item]);
    }
    let surface = match c.receiver {
        "window.localStorage" | "globalThis.localStorage" | "localStorage" => "localStorage",
        "window.sessionStorage" | "sessionStorage" => "sessionStorage",
        _ if c.from("@react-native-async-storage/async-storage") => "AsyncStorage",
        _ => return None,
    };
    let op = match c.method {
        "getItem" | "multiGet" | "mergeItem" | "multiMerge" => "read",
        "setItem" | "multiSet" => "write",
        "removeItem" | "multiRemove" => "delete",
        _ => return None,
    };
    let key = *c.args.first()?;
    if c.method.starts_with("multi") && key.kind() == "array" {
        return Some(
            children(key)
                .into_iter()
                .filter_map(|n| {
                    if n.kind() == "array" {
                        n.named_child(0)
                    } else {
                        Some(n)
                    }
                })
                .map(|n| hit(surface, op, n))
                .collect(),
        );
    }
    Some(vec![hit(surface, op, key)])
}
