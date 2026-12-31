import redis
r=redis.Redis()
r.get(f"user:{uid}")
