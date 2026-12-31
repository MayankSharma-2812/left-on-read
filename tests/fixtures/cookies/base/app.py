from fastapi import Request
def read(req: Request):
 return req.cookies.get("sid")
