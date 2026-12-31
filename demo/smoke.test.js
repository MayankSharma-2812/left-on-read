// A fresh installation has no previously saved keys.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const vm = require("node:vm")
const ctx = {localStorage:{ getItem: () => null }}
vm.runInNewContext(fs.readFileSync(__dirname+"/keys.js","utf8"),ctx)
assert.equal(ctx.readSession(),null)
assert.equal(ctx.readCart().length,0)
console.log("Fresh session and empty cart pass")
