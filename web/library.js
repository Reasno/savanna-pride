addToLibrary({
  savanna_observe(page, x, z, time, chapter, zh, frame) {
    globalThis.savannaState = { page, x, z, time, chapter, zh: !!zh, frame };
  },
  savanna_inspection_enabled() {
    globalThis.savannaInspectionEnabled ??= new URLSearchParams(location.search).has("playtest");
    return globalThis.savannaInspectionEnabled ? 1 : 0;
  },
  savanna_inspect__deps: ["$UTF8ToString"],
  savanna_inspect(ptr) {
    globalThis.savannaInspection = JSON.parse(UTF8ToString(ptr));
  },
  savanna_active() {
    if (globalThis.savannaPauseRequested) {
      globalThis.savannaPauseRequested = false;
      return 0;
    }
    return globalThis.gizletInput?.active() ? 1 : 0;
  },
  savanna_register_checkpoint__deps: ["$getWasmTableEntry"],
  savanna_register_checkpoint(callback, runtime) {
    globalThis.savannaCheckpoint = () => getWasmTableEntry(callback)(runtime);
  },
  savanna_width() { return globalThis.gizletViewport?.pixelWidth ?? 1024; },
  savanna_height() { return globalThis.gizletViewport?.pixelHeight ?? 768; },
  savanna_load__deps: ["$stringToNewUTF8"],
  savanna_load(backup) {
    const storage = globalThis.gizletInput.storage;
    const data = storage.getItem("savanna.journey" + (backup ? ".backup" : ""));
    return data ? stringToNewUTF8(data) : 0;
  },
  savanna_free__deps: ["free"],
  savanna_free(ptr) { _free(ptr); },
  savanna_save__deps: ["$UTF8ToString"],
  savanna_save(ptr, keepPrimary) {
    const storage = globalThis.gizletInput.storage;
    const key = "savanna.journey";
    try {
      const json = UTF8ToString(ptr);
      if (keepPrimary) {
        const old = storage.getItem(key);
        if (old) storage.setItem(key + ".backup", old);
      }
      storage.setItem(key, json);
      return storage.getItem(key) === json ? 1 : 0;
    } catch { return 0; }
  },
});
