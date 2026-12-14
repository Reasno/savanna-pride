import http from "node:http";
import { readFile } from "node:fs/promises";
import { resolve, extname, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const webRoot = resolve(process.env.SAVANNA_WEB_ROOT || resolve(root, "dist/web"));
const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--locked", "--offline", "--format-version", "1"], { cwd:root, encoding:"utf8" }));
const input = resolve(dirname(metadata.packages.find(p => p.name === "gizlet-device-input").manifest_path), "web/src");
const prefix = "/play/github.com/example/savanna-pride/v1/";
const mime = { ".html":"text/html", ".js":"text/javascript", ".wasm":"application/wasm", ".css":"text/css", ".png":"image/png" };
export function serve(port=0) {
  return new Promise(resolveServer => {
    const server = http.createServer(async (req,res) => {
      const pathname = new URL(req.url, "http://localhost").pathname;
      if (pathname === "/favicon.ico") { res.writeHead(204); res.end(); return; }
      let base = webRoot, relative = pathname.slice(1);
      if (pathname === "/host.html") { base = resolve(root,"web"); relative = "host.html"; }
      else if (pathname.startsWith("/sdk/input/")) { base = input; relative = pathname.slice(11); if (relative === "1.js") relative = "index.js"; }
      else if (pathname.startsWith(prefix)) { relative = pathname.slice(prefix.length); }
      if (!relative || relative.endsWith("/")) relative += "index.html";
      const file = resolve(base, relative);
      if (!file.startsWith(base + "/")) { res.writeHead(403); res.end(); return; }
      try {
        const bytes = await readFile(file);
        const headers = { "Content-Type":mime[extname(file)] || "application/octet-stream", "Access-Control-Allow-Origin":"*", "Cache-Control":"no-store" };
        if (pathname.startsWith(prefix)) {
          headers["Content-Security-Policy"] = `sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' http://127.0.0.1:${server.address().port}${prefix} http://127.0.0.1:${server.address().port}/sdk/input/; style-src 'unsafe-inline' http://127.0.0.1:${server.address().port}${prefix}; connect-src http://127.0.0.1:${server.address().port}${prefix}; img-src data: blob:; media-src blob:`;
        }
        res.writeHead(200, headers); res.end(bytes);
      } catch { res.writeHead(404); res.end("Not found"); }
    });
    server.listen(port, "127.0.0.1", () => resolveServer(server));
  });
}
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const server = await serve(Number(process.argv[2] || 4173));
  console.log(`Savanna Pride: http://127.0.0.1:${server.address().port}`);
}
