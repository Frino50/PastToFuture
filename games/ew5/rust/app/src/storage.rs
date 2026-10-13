//! Stockage des sauvegardes : sur PC, un fichier `<clé>.json` par clé, dans le dossier des
//! données de l'utilisateur (`%APPDATA%\EpicWar5Rust` sous Windows, `~/Library/Application
//! Support/EpicWar5Rust` sous macOS, `$XDG_DATA_HOME/ew5-rust` ou `~/.local/share/ew5-rust` sous
//! Linux ; `EW5_SAVE_DIR` le remplace) ; sur le web, le stockage du navigateur (localStorage),
//! avec les mêmes clés que la version web actuelle : ses sauvegardes se reprennent telles quelles.

#[cfg(not(target_arch = "wasm32"))]
fn dir() -> std::path::PathBuf {
    use std::path::PathBuf;
    if let Ok(d) = std::env::var("EW5_SAVE_DIR") {
        return PathBuf::from(d);
    }
    let home = || std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    if cfg!(target_os = "windows") {
        std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| home())
            .join("EpicWar5Rust")
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support/EpicWar5Rust")
    } else {
        std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| home().join(".local/share"))
            .join("ew5-rust")
    }
}

/// Valeur rangée sous `key`, s'il y en a une.
pub fn read(key: &str) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read_to_string(dir().join(format!("{key}.json"))).ok()
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::storage_get(key)
    }
}

/// Range `value` sous `key` (sans erreur visible : la partie continue si le disque refuse).
pub fn write(key: &str, value: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let d = dir();
        let path = d.join(format!("{key}.json"));
        let tmp = d.join(format!("{key}.json.tmp"));
        // écrit à côté puis remplace : une coupure ne laisse pas de sauvegarde à moitié écrite
        let ok = std::fs::create_dir_all(&d)
            .and_then(|_| std::fs::write(&tmp, value))
            .and_then(|_| std::fs::rename(&tmp, &path));
        if let Err(e) = ok {
            log::warn!("Sauvegarde impossible ({}) : {e}", path.display());
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::storage_set(key, value);
    }
}

pub fn remove(key: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = std::fs::remove_file(dir().join(format!("{key}.json")));
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::storage_remove(key);
    }
}
