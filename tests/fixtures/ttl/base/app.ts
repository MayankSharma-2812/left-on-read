import Redis from "ioredis";const r=new Redis(); r.get("cart");r.set("cart","x","EX",30)
