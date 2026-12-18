import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { serve } from "./server.mjs";

// One native-sized, unretouched canvas per store slot, in listing order.
const shots = [
  ["pride", "pride", 1, true],
  ["water", "water", 1, false],
  ["giraffe", "wildlife-giraffe", 1, true],
  ["combat", "combat-melee", 1, false],
  ["story", "story-1", 7, false],
  ["den", "den-assignment", 3, false],
];
const dest = resolve(process.argv[2] || "store/screenshots");
await mkdir(dest, {recursive:true});
const server = await serve();
const browser = await chromium.launch({headless:true, args:["--enable-unsafe-swiftshader"]});
try {
  const page = await browser.newPage({viewport:{width:1024,height:768},deviceScaleFactor:1});
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", msg => {
    if (msg.type()==="error" || /SHADER:.*fail|Failed to compile/.test(msg.text())) errors.push(msg.text());
  });
  for (const [file,scene,expected,photo] of shots) {
    const query = new URLSearchParams({scene,zh:"1"});
    if (photo) query.set("photo","1");
    await page.goto(`http://127.0.0.1:${server.address().port}/host.html?${query}`);
    const canvas = page.locator("iframe").contentFrame().locator("canvas");
    const frame = await (await canvas.elementHandle()).ownerFrame();
    await frame.waitForFunction(p => globalThis.savannaState?.frame > 12 && savannaState.page === p, expected);
    assert.deepEqual(await canvas.evaluate(c => [c.width,c.height,(c.getContext("webgl2") || c.getContext("webgl")).getError()]),[1024,768,0]);
    await canvas.screenshot({path:resolve(dest,file+".png")});
  }
  assert.deepEqual(errors,[]);
  console.log(`Captured ${shots.length} Chinese game screens at 1024×768.`);
} finally {
  await browser.close();
  await new Promise(r => server.close(r));
}
