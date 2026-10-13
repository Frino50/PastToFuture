//! Lecture des assets (`public/assets/`) : sur PC depuis le disque, sur le web par `fetch`.
//! Les chemins sont relatifs au dossier des assets (ex. `sprites/index.json`).
//!
//! Sur le web, un fichier lu attend le réseau : les chargements annoncent d'abord tout ce qu'ils
//! vont lire (`prefetch`), téléchargé en même temps, puis le lisent dans l'ordre comme sur PC.

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, collections::HashMap, rc::Rc};

use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct Assets {
    #[cfg(not(target_arch = "wasm32"))]
    root: std::path::PathBuf,
    #[cfg(target_arch = "wasm32")]
    root: String,
    /// fichiers téléchargés d'avance (`prefetch`), rendus une fois par `read`
    #[cfg(target_arch = "wasm32")]
    fetched: Rc<RefCell<HashMap<String, Result<Vec<u8>, String>>>>,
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
        Self {
            root: "/assets".into(),
            fetched: Rc::default(),
        }
    }

    /// Octets d'un fichier.
    pub async fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::fs::read(self.root.join(path)).map_err(|e| format!("{path} : {e}"))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let early = self.fetched.borrow_mut().remove(path);
            match early {
                Some(r) => r,
                None => crate::web::fetch_bytes(&self.url(path)).await,
            }
        }
    }

    /// Télécharge ces fichiers tous en même temps, pour les `read` qui suivent (web ; sur PC, le
    /// disque répond tout de suite : rien à faire).
    pub async fn prefetch(&self, paths: &[String]) {
        #[cfg(target_arch = "wasm32")]
        {
            let mut wanted: Vec<&String> = Vec::new();
            for p in paths {
                if !wanted.contains(&p) && !self.fetched.borrow().contains_key(p) {
                    wanted.push(p);
                }
            }
            let urls: Vec<String> = wanted.iter().map(|p| self.url(p)).collect();
            let results = futures_util::future::join_all(urls.iter().map(|u| crate::web::fetch_bytes(u))).await;
            self.fetched.borrow_mut().extend(wanted.into_iter().cloned().zip(results));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = paths;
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
