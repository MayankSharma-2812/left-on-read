import Redis from "ioredis";const r=new Redis(); r.get("bag");r.set("bag","x","EX",30)
