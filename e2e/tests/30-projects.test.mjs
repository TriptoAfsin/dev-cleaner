// Project build folders: scan a folder, only real artifacts are listed,
// delete a selection, and the backend refuses anything else.
import { test, before, after } from "node:test"
import assert from "node:assert/strict"
import { existsSync } from "node:fs"
import path from "node:path"
import { PROJECTS, launch, seedProjects } from "../lib/harness.mjs"

let ctx
before(async () => {
  seedProjects()
  ctx = await launch()
  await ctx.settings({ projectRoots: [PROJECTS] })
})
after(async () => ctx?.stop())

const rows = () => ctx.s.exec(`return [...document.querySelectorAll('[data-testid=artifact-list] li')].map(li => li.innerText)`)

test("before a scan the page explains what to do", async () => {
  await ctx.nav("projects")
  assert.match(await ctx.text(), /Scan a folder of projects/)
  assert.match(await ctx.s.exec(`return document.querySelector('[data-testid=project-root]').innerText`), /dc-e2e-projects/)
})

test("scanning lists node_modules, the Rust target and the venv, and no decoys", async () => {
  await ctx.click("scan-projects")
  await ctx.s.waitFor(async () => (await rows()).length === 3 && /Found 3/.test(await ctx.text()), "three artifacts")
  const r = (await rows()).join("\n")
  assert.match(r, /web[\s\S]*node_modules/)
  assert.match(r, /rs[\s\S]*Rust target/)
  assert.match(r, /py[\s\S]*Python venv/)
  assert.doesNotMatch(r, /loose|docs/)
})

test("kind chips filter the list", async () => {
  await (await ctx.button("Rust target")).click()
  await ctx.s.waitFor(async () => (await rows()).length === 1, "one row for Rust")
  await (await ctx.button("All")).click()
  await ctx.s.waitFor(async () => (await rows()).length === 3, "all rows back")
})

// Places: clicked in the page itself, since their paths hold backslashes
// that a CSS selector would need escaped.
const WEB = path.join(PROJECTS, "web")
const clickPlace = (p) => ctx.s.exec(`[...document.querySelectorAll('[data-testid=project-root] button[aria-pressed]')].find(b => b.title === arguments[0]).click()`, p)
const tickPlace = (p) => ctx.s.exec(`[...document.querySelectorAll('[data-testid=project-root] input')].find(i => i.getAttribute('aria-label') === 'Scan ' + arguments[0]).click()`, p)
const scanLabel = () => ctx.s.exec(`return document.querySelector('[data-testid=scan-projects]').innerText`)

test("adding a drive from the menu lists the drives and never starts a scan", async () => {
  await ctx.click("add-drive")
  await ctx.s.waitFor(() => ctx.s.exec(`return !!document.querySelector('[role=menu][aria-label=Drives]')`), "drive menu")
  assert.match(await ctx.s.exec(`return document.querySelector('[role=menu][aria-label=Drives]').textContent`), /Scan a whole drive/)
  await ctx.s.exec(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))`)
  await ctx.s.waitFor(() => ctx.s.exec(`return !document.querySelector('[role=menu][aria-label=Drives]')`), "menu closed")
  assert.equal((await rows()).length, 3, "the results are untouched")
})

test("a folder inside another place is covered, not walked twice, and filters the list", async () => {
  await ctx.settings({ projectRoots: [PROJECTS, WEB] })
  await ctx.nav("projects")
  assert.match(await scanLabel(), /Scan 1 place$/)
  assert.match(await ctx.s.exec(`return document.querySelector('[data-testid=project-root]').innerText`), /Covered by dc-e2e-projects/)
  await ctx.click("scan-projects")
  await ctx.s.waitFor(async () => (await rows()).length === 3, "three artifacts")
  await clickPlace(WEB)
  await ctx.s.waitFor(async () => (await rows()).length === 1, "only web's build folder")
  assert.match((await rows()).join("\n"), /web[\s\S]*node_modules/)
  await (await ctx.button("Everywhere")).click()
  await ctx.s.waitFor(async () => (await rows()).length === 3, "everything again")
})

test("unticking a place skips it and hides its results until ticked again", async () => {
  await tickPlace(PROJECTS)
  // The web folder is no longer covered, so it is the one place to scan.
  await ctx.s.waitFor(async () => /Scan 1 place$/.test(await scanLabel()) && (await rows()).length === 1, "only web's results")
  await tickPlace(PROJECTS)
  await ctx.s.waitFor(async () => (await rows()).length === 3, "all three back")
})

test("deleting a selected node_modules removes it and leaves source and other projects", async () => {
  const { s } = ctx
  await (await s.find('[aria-label="Select web node_modules"]')).click()
  await ctx.click("delete-artifacts")
  await s.waitFor(() => s.byText("[role=dialog]", "npm / pnpm / yarn / bun install"), "dialog shows how to restore")
  await ctx.click("confirm-delete")
  await s.waitFor(async () => (await rows()).length === 2, "row removed")
  assert.equal(existsSync(path.join(PROJECTS, "web", "node_modules")), false)
  assert.equal(existsSync(path.join(PROJECTS, "web", "src", "index.ts")), true)
  assert.equal(existsSync(path.join(PROJECTS, "rs", "target")), true)
})

test("the backend refuses to delete a folder that is not a build artifact", async () => {
  const res = await ctx.s.invoke("delete_artifacts", { paths: [path.join(PROJECTS, "web", "src"), path.join(PROJECTS, "docs", "target")] })
  assert.ok(res.every((r) => !r.ok))
  assert.equal(existsSync(path.join(PROJECTS, "web", "src", "index.ts")), true)
  assert.equal(existsSync(path.join(PROJECTS, "docs", "target", "notes.md")), true)
})
