import redis
r=redis.Redis()
r.get("a")
r.set("a","value",ex=60)
