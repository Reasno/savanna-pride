import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const output = process.env.SAVANNA_MODEL_OUTPUT || "/tmp/savanna-pride-build/lion-review";
await mkdir(output, { recursive:true });
const server = await serve();
const browser = await chromium.launch({
  headless:true, executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE,
  args:["--enable-unsafe-swiftshader"],
});
const errors = [];
const jump = Array.from({length:30},(_,i)=>`jump-${i}`);
const stability = process.argv.includes("--stability");
const scenes = process.argv.includes("--portraits") ?
  ["three-quarter","rear","face","lioness","cub","rival","animal-zebra","animal-gazelle","jump-12"] :
  process.argv.includes("--drinking") ?
  ["three-quarter", "rear", "lioness", "rival",
    ...["gazelle", "zebra", "warthog", "buffalo"].flatMap(s =>
      [0, 8, 16, 24].map(i => `animal-${s}-drink-${i}`))] : process.argv.includes("--gaits") ?
  ["gazelle","zebra","warthog","buffalo","hyena","giraffe","elephant"].flatMap(s=>
    [0,5,10,15,20].map(i=>`animal-${s}-run-${i}`)) : process.argv.includes("--wildlife") ? [
  "animal-giraffe", "animal-elephant", "corpse-giraffe", "corpse-elephant", "bones-giraffe", "bones-elephant",
] : stability ? [
  "three-quarter", "rear", "lioness", "rival",
  ...["gazelle", "zebra", "warthog", "buffalo", "hyena"].map(s=>`animal-${s}`),
  ...["walk", "run"].flatMap(s=>Array.from({length:24},(_,i)=>`stride-${s}-${i}`)),
] : process.argv.includes("--dodge") ?
  ["left", "right", "back", "forward"].flatMap(side=>Array.from({length:16},(_,i)=>`dodge-${side}-${i}`))
  : process.argv.includes("--jump") ? jump
  : process.argv.includes("--quick") ? ["three-quarter","front","side","rear","face","lioness",jump[12]]
  : ["three-quarter","front","side","top","rear","face","roar","pounce","stalk","lioness","cub","rival","lod",
    ...Array.from({length:8},(_,i)=>`walk-${i}`),...Array.from({length:8},(_,i)=>`run-${i}`), ...jump];
try {
  const page = await browser.newPage({viewport:stability ? {width:640,height:480} : {width:1024,height:768},deviceScaleFactor:1});
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => {
    if (m.type() === "error" || /Failed to compile|SHADER:.*fail|Cannot initialize/.test(m.text())) errors.push(m.text());
  });
  for (const scene of scenes) {
    await page.goto(`http://127.0.0.1:${server.address().port}/host.html?scene=model-${scene}`);
    const frame = await page.locator("iframe").contentFrame().locator("canvas").elementHandle().then(h=>h.ownerFrame());
    await frame.waitForFunction(()=>globalThis.savannaState?.frame>12,null,{timeout:60000});
    assert.equal(await frame.evaluate(()=>globalThis.savannaState.page), 1, `model capture is playing: ${scene}`);
    await frame.locator("canvas").screenshot({path:resolve(output,`${scene}.png`)});
  }
  await page.setViewportSize({width:640,height:480});
  await page.goto(`http://127.0.0.1:${server.address().port}/host.html?scene=model-three-quarter`);
  const frame = await page.locator("iframe").contentFrame().locator("canvas").elementHandle().then(h=>h.ownerFrame());
  await frame.waitForFunction(()=>globalThis.savannaState?.frame>12,null,{timeout:60000});
  await frame.locator("canvas").screenshot({path:resolve(output,"three-quarter-640.png")});
  assert.deepEqual(errors,[]);
  const report = {status:"captured",browser:browser.version(),scenes,errors,output};
  await writeFile(resolve(output,"captures.json"),JSON.stringify(report,null,2)+"\n");
  console.log(JSON.stringify(report,null,2));
} finally {
  await browser.close();
  server.close();
}
