//! Lecture des assets (`public/assets/`) : sur PC depuis le disque, sur le web par `fetch`.
//! Les chemins sont relatifs au dossier des assets (ex. `sprites/index.json`).

use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct Assets {
    #[cfg(not(target_arch = "wasm32"))]
    root: std::path::PathBuf,
    #[cfg(target_arch = "wasm32")]
    root: String,
}

impl Assets {
    /// Dossier des assets : sur PC `assets/` à côté de l'exécutable, sinon `public/assets/` du
    /// projet (lancement par cargo) ; sur le web, `/assets`.
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let candidates = [
                std::env::var("EW5_ASSETS").map(std::path::PathBuf::from).ok(),
                std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("assets"))),
                Some(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../public/assets")),
            ];
            let root = candidates
                .into_iter()
                .flatten()
                .find(|p| p.join("data/game.json").exists())
                .unwrap_or_else(|| "assets".into());
            Self { root }
        }
        #[cfg(target_arch = "wasm32")]
        Self { root: "/assets".into() }
    }

    /// Octets d'un fichier.
    pub async fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::fs::read(self.root.join(path)).map_err(|e| format!("{path} : {e}"))
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::fetch_bytes(&self.url(path)).await
        }
    }

    /// Adresse d'un fichier (web : ce que le navigateur lit lui-même, comme les musiques).
    #[cfg(target_arch = "wasm32")]
    pub fn url(&self, path: &str) -> String {
        format!("{}/{}", self.root, path)
    }

    /// Fichier JSON lu dans le type demandé.
    pub async fn json<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let bytes = self.read(path).await?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{path} : {e}"))
    }
}

impl Default for Assets {
    fn default() -> Self {
        Self::new()
    }
}
