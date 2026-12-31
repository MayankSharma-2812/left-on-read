// Browser storage survives deployment. Only the key reader changes between builds.
const assert = require("node:assert/strict")
const {execFileSync} = require("node:child_process")
const {chromium} = require("playwright")
const git = (...args) => execFileSync("git", args, {encoding: "utf8"}).trim()
const snapshot = require("./evidence/checks.json")
const versions = [snapshot.demo[0].base, snapshot.demo[0].head, snapshot.demo[1].head]

async function run() {
  const browser = await chromium.launch({executablePath: process.env.CHROMIUM_PATH})
  try {
    const page = await browser.newPage({viewport: {width: 1360, height: 780}})
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    let revision = versions[0]
    await page.route("http://localhost:8040/**", route => {
      const file = new URL(route.request().url()).pathname.slice(1)
      if (!["index.html", "shop.css", "keys.js"].includes(file)) return route.abort()
      const body = git("show", revision + ":demo/" + file)
      const contentType = {"js":"application/javascript","html":"text/html","css":"text/css"}[file.split(".").pop()]
      return route.fulfill({body, contentType})
    })
    const stages = []
    async function verify(stage, signedIn, count, total) {
      const account = await page.locator("#account").innerText()
      const items = await page.locator("#items .item").count()
      const subtotal = (await page.locator("#total").innerText()).split("$").pop()
      assert.equal(account, signedIn ? "Signed in as Guest" : "Signed out")
      assert.equal(items, count)
      assert.equal(subtotal, String(total))
      stages.push({stage, commit: git("rev-parse", revision), account, items, total})
    }
    await page.goto("http://localhost:8040/index.html")
    await verify("Fresh", false, 0, 0)
    await page.getByText("Reset demo").click()
    await verify("Seed", true, 3, 92)
    const stored = () => page.evaluate(() => JSON.stringify(Object.entries(localStorage).sort()))
    const original = await stored()
    revision = versions[1]
    await page.reload()
    await verify("Rename", false, 0, 0)
    assert.equal(await stored(), original)
    revision = versions[2]
    await page.reload()
    await verify("Fallback", true, 3, 92)
    assert.equal(await stored(), original)
    await page.getByRole("button", {name: "Remove Blue hour"}).click()
    await page.reload()
    await verify("Remove and reload", true, 2, 60)
    await page.getByRole("button", {name: "Add to bag"}).first().click()
    await page.reload()
    await verify("Add and reload", true, 3, 92)
    await page.setViewportSize({width:390,height:844})
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    await page.evaluate(() => {
      localStorage.setItem("saved_cart", "[1]")
      localStorage.setItem("shop_session", "")
    })
    await page.reload()
    await verify("New values take precedence", false, 1, 24)
    await page.evaluate(() => localStorage.clear())
    await page.reload()
    await verify("Clear", false, 0, 0)
    assert.deepEqual(errors, [])
    console.log(JSON.stringify({chromium:browser.version(), stages, storageUnchangedAcrossDeploys:true,
      overflowAt390:false, pageErrors:errors}, null, 2))
  } finally {
    await browser.close()
  }
}
run().catch(error => { console.error(error); process.exitCode = 1 })
