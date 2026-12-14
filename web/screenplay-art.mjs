import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { resolve } from "node:path";
import { mkdir } from "node:fs/promises";

const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 1024, height: 576 } });
const page = await context.newPage();
const output = resolve("/tmp/savanna-pride-build/engine-tableaux");
await mkdir(output, { recursive: true });
try {
  for (let i = 0; i < 15; i++) {
    await page.goto(`http://127.0.0.1:${server.address().port}/host.html?scene=tableau-${i}&photo=1`);
    const canvas = await page.locator("iframe").contentFrame().locator("canvas").elementHandle();
    const frame = await canvas.ownerFrame();
    await frame.waitForFunction(() => globalThis.savannaState?.frame > 12);
    await frame.locator("canvas").screenshot({ path: resolve(output, `${i}.png`) });
    console.log(`Rendered screenplay image ${i + 1}/15`);
  }
} finally {
  await context.close();
  await browser.close();
  server.close();
}
