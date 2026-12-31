use super::*;
pub(super) fn detect<'a>(c: &Call<'a>) -> Option<Vec<Hit<'a>>> {
    if c.from("bullmq")
        && ["Queue", "QueueEvents", "Worker"]
            .iter()
            .any(|k| c.origin.ends_with(k) || c.method == *k)
    {
        return Some(vec![hit(
            "BullMQ",
            if c.method == "Queue" { "write" } else { "read" },
            *c.args.first()?,
        )]);
    }
    if c.from("celery") || c.from("kombu") {
        if c.method == "Queue" {
            return Some(vec![hit("Celery", "read", *c.args.first()?)]);
        }
        return Some(vec![hit(
            "Celery",
            if matches!(c.method, "task" | "shared_task") {
                "read"
            } else {
                "write"
            },
            c.option("queue")?,
        )]);
    }
    if !(c.from("socket.io")
        || c.from("socket.io-client")
        || c.from("socketio")
        || c.from("ws")
        || c.origin.contains("#WebSocket")
        || c.receiver == "socket" && c.s.contains("new WebSocket(")
        || c.receiver == "socket" && c.s.contains("from 'socket.io'"))
    {
        return None;
    }
    let op = match c.method {
        "on" | "once" | "addEventListener" => "read",
        "emit" => "publish",
        _ => return None,
    };
    let key = *c.args.first()?;
    if matches!(
        unquote(source(key, c.s)),
        "connect"
            | "disconnect"
            | "connect_error"
            | "disconnecting"
            | "connection"
            | "open"
            | "close"
            | "message"
            | "error"
            | "ping"
            | "pong"
            | "newListener"
            | "removeListener"
    ) {
        return None;
    }
    Some(vec![hit("WebSocket", op, key)])
}
