use super::*;
pub(super) fn detect<'a>(c: &Call<'a>) -> Option<Vec<Hit<'a>>> {
    if !(c.from("redis") || c.from("ioredis") || c.from("redis.asyncio")) || c.receiver.is_empty() {
        return None;
    }
    let op = match c.method.to_lowercase().as_str() {
        "get" | "hget" | "hgetall" | "lrange" | "smembers" | "exists" | "incr" | "getdel"
        | "mget" => "read",
        "set" | "hset" | "setex" | "psetex" | "setnx" | "lpush" | "sadd" | "expire" | "pexpire" => {
            "write"
        }
        "del" | "delete" | "unlink" => "delete",
        _ => return None,
    };
    let mut item = hit("Redis", op, *c.args.first()?);
    item.ttl = matches!(
        c.method.to_lowercase().as_str(),
        "expire" | "pexpire" | "setex" | "psetex"
    ) || ["ex", "px", "EX", "PX", "expiration"]
        .iter()
        .any(|x| c.option(x).is_some())
        || c.args
            .iter()
            .skip(2)
            .any(|n| matches!(unquote(source(*n, c.s)), "EX" | "PX"));
    Some(vec![item])
}
