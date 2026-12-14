import { readFile, writeFile, copyFile, readdir } from "node:fs/promises";
import { resolve } from "node:path";

const cache = "/tmp/savanna-pride-build";
const groups = ["modules","lifecycle","integration","screenshots"];
const results = [];
for (const group of groups) {
  const report = JSON.parse(await readFile(resolve(cache,`browser-${group}/report.json`),"utf8"));
  if (report.status !== "passed") throw new Error(`${group}: ${report.status}`);
  results.push(...report.results.filter(r => ![
    "15 screenplay scenes","screenplay field actors","screenplay dialogue"
  ].includes(r.mode)));
}
for (const group of ["story","field","narrative"]) {
  const report = JSON.parse(await readFile(resolve(cache,`browser-font-${group}/report.json`),"utf8"));
  if (report.status !== "passed") throw new Error(`${group}: not passed`);
  results.push(...report.results);
}
const checks = results.reduce((count,r) => count + r.checks.length,0);
await writeFile("previews/screenplay-browser-checks.json",
  JSON.stringify({status:"passed",checks,results},null,2)+"\n");
for (const name of await readdir(resolve(cache,"browser-modules"))) {
  if (name.startsWith("screenplay-") && name.endsWith(".png")) {
    await copyFile(resolve(cache,"browser-modules",name),resolve("previews",name));
  }
}
for (const group of ["story","field","narrative"]) {
  for (const name of await readdir(resolve(cache,`browser-font-${group}`))) {
    if (name.startsWith("screenplay-") && name.endsWith(".png")) {
      await copyFile(resolve(cache,`browser-font-${group}`,name),resolve("previews",name));
    }
  }
}
for (const name of ["den-zh-640.png","combat-melee-zh-640.png"]) {
  await copyFile(resolve(cache,"browser-screenshots",name),resolve("previews",`screenplay-${name}`));
}
for (const i of [3,14]) {
  await copyFile(resolve(cache,"browser-font-story",`screenplay-${i}-zh.png`),
    resolve("previews",`screenplay-story-${i}-zh-640.png`));
}
console.log(`Saved ${checks} browser checks and current screenshots.`);
