use std::path::PathBuf;

fn root() -> PathBuf {
    #[cfg(target_os = "emscripten")]
    return PathBuf::from("/assets");

    #[cfg(not(target_os = "emscripten"))]
    {
        if let Some(app) = std::env::var_os("GIZLET_APP_DIR") {
            return PathBuf::from(app).join("assets");
        }
        if let Ok(executable) = std::env::current_exe()
            && let Some(app) = executable.parent().and_then(|bin| bin.parent())
            && app.join("manifest.json").is_file()
        {
            return app.join("assets");
        }
        PathBuf::from("assets")
    }
}

pub fn read(name: &str) -> Vec<u8> {
    let path = root().join(name);
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!("Cannot read game asset {}: {error}", path.display());
    })
}
