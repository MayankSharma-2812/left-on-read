use super::*;
pub(super) fn detect<'a>(c: &Call<'a>) -> Option<Vec<Hit<'a>>> {
    let op = match (c.receiver, c.method) {
        ("req.cookies" | "request.cookies" | "req.signedCookies", "get") => "read",
        ("res" | "response", "cookie" | "set_cookie") => "write",
        ("res" | "response", "clearCookie" | "delete_cookie") => "delete",
        (_, "get" | "set" | "remove") if c.from("js-cookie") => match c.method {
            "get" => "read",
            "set" => "write",
            _ => "delete",
        },
        _ => return None,
    };
    Some(vec![hit(
        "cookie",
        op,
        c.args.first().copied().or_else(|| c.option("key"))?,
    )])
}
