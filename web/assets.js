// Emscripten runs this before main, with its virtual filesystem available.
Module.preRun = (Module.preRun || []).concat(() => {
  const dependency = "savanna-assets";
  addRunDependency(dependency);
  const url = new URL("./assets/", document.baseURI);
  const fetchAsset = async (name) => {
    const response = await fetch(new URL(name, url), { credentials: "omit" });
    if (!response.ok) throw new Error(`Game asset ${name}: HTTP ${response.status}`);
    return response;
  };
  async function load() {
    const files = await (await fetchAsset("files.json")).json();
    let next = 0;
    await Promise.all(Array.from({ length: 4 }, async () => {
      while (next < files.length) {
        const name = files[next++];
        const path = `/assets/${name}`;
        const bytes = new Uint8Array(await (await fetchAsset(name)).arrayBuffer());
        FS.mkdirTree(path.slice(0, path.lastIndexOf("/")));
        FS.writeFile(path, bytes, { canOwn: true });
      }
    }));
  }
  load().then(() => removeRunDependency(dependency), (error) => abort(error));
});
