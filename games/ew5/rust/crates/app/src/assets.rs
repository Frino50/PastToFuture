//! Lecture des assets (`public/assets/`) : sur PC depuis le disque, sur le web par `fetch`.
//! Les chemins sont relatifs au dossier des assets (ex. `sprites/index.json`).
//!
//! Sur le web, un fichier lu attend le réseau : les chargements annoncent d'abord tout ce qu'ils
//! vont lire (`prefetch`), téléchargé en même temps, puis le lisent dans l'ordre comme sur PC.
//! Le site publié porte un manifeste (`assets/manifest.json`, chemin → empreinte du contenu, fait
//! par `asset-manifest.mjs`) : chaque fichier est demandé avec son empreinte dans l'adresse et
//! gardé dans le cache du jeu (Cache API du navigateur), sans plus jamais redemander au serveur ;
//! un fichier remplacé change d'empreinte, donc d'adresse, et l'ancien quitte le cache. Sans
//! manifeste (`trunk serve`), le navigateur redemande à chaque fois si sa copie est à jour.
//!
//! Sur PC, les assets peuvent être rangés à la fin du `.exe` lui-même (`pack_assets`, commande
//! `pnpm ew5-rust:exe`) : un seul fichier à copier n'importe où. Windows ne lit que le début du
//! fichier pour lancer le programme ; le jeu retrouve ses fichiers par l'index de la fin.

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, collections::HashMap, rc::Rc};
#[cfg(not(target_arch = "wasm32"))]
use std::{collections::HashMap, sync::Arc};

use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct Assets {
    #[cfg(not(target_arch = "wasm32"))]
    root: std::path::PathBuf,
    /// assets rangés à la fin du `.exe`, s'il y en a
    #[cfg(not(target_arch = "wasm32"))]
    pack: Option<Arc<Pack>>,
    #[cfg(target_arch = "wasm32")]
    root: String,
    /// fichiers téléchargés d'avance (`prefetch`), rendus une fois par `read`
    #[cfg(target_arch = "wasm32")]
    fetched: Rc<RefCell<HashMap<String, Result<Vec<u8>, String>>>>,
    /// empreinte de chaque fichier (manifeste du site publié ; vide en développement)
    #[cfg(target_arch = "wasm32")]
    versions: Rc<HashMap<String, String>>,
}

impl Assets {
    /// Assets du jeu. Sur PC, dans l'ordre : le dossier `EW5_ASSETS`, ceux rangés dans le `.exe`,
    /// `assets/` à côté du `.exe`, `public/assets/` du projet (lancement par cargo) ; sur le web,
    /// `/assets`.
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let env = std::env::var("EW5_ASSETS").map(std::path::PathBuf::from).ok();
            if env.is_none() {
                if let Some(pack) = Pack::open_exe() {
                    return Self {
                        root: "assets".into(),
                        pack: Some(Arc::new(pack)),
                    };
                }
            }
            let candidates = [
                env,
                std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("assets"))),
                Some(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../public/assets")),
            ];
            let root = candidates
                .into_iter()
                .flatten()
                .find(|p| p.join("data/game.json").exists())
                .unwrap_or_else(|| "assets".into());
            Self { root, pack: None }
        }
        #[cfg(target_arch = "wasm32")]
        Self {
            root: "/assets".into(),
            fetched: Rc::default(),
            versions: Rc::default(),
        }
    }

    /// Assets du site, avec son manifeste s'il en a un (le seul fichier toujours redemandé).
    #[cfg(target_arch = "wasm32")]
    pub async fn web() -> Self {
        let mut assets = Self::new();
        let url = format!("{}/manifest.json", assets.root);
        if let Ok(bytes) = crate::web::fetch_bytes(&url).await {
            match serde_json::from_slice(&bytes) {
                Ok(versions) => assets.versions = Rc::new(versions),
                Err(e) => log::warn!("{url} : {e}"),
            }
        }
        // les fichiers remplacés depuis la dernière visite quittent le cache, sans retarder le jeu
        let keep = assets.versions.keys().map(|p| assets.url(p)).collect();
        wasm_bindgen_futures::spawn_local(crate::web::prune_cache(keep));
        assets
    }

    /// Octets d'un fichier par le réseau, ou par le cache du jeu s'il est dans le manifeste.
    #[cfg(target_arch = "wasm32")]
    async fn download(&self, path: &str) -> Result<Vec<u8>, String> {
        let url = self.url(path);
        if self.versions.contains_key(path) {
            crate::web::fetch_versioned(&url).await
        } else {
            crate::web::fetch_bytes(&url).await
        }
    }

    /// Octets d'un fichier.
    pub async fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match &self.pack {
                Some(pack) => pack.read(path),
                None => std::fs::read(self.root.join(path)).map_err(|e| format!("{path} : {e}")),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let early = self.fetched.borrow_mut().remove(path);
            match early {
                Some(r) => r,
                None => self.download(path).await,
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
            let results = futures_util::future::join_all(wanted.iter().map(|p| self.download(p))).await;
            self.fetched.borrow_mut().extend(wanted.into_iter().cloned().zip(results));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = paths;
    }

    /// Adresse d'un fichier (web : ce que le navigateur lit lui-même, comme les musiques), avec
    /// son empreinte s'il est dans le manifeste.
    #[cfg(target_arch = "wasm32")]
    pub fn url(&self, path: &str) -> String {
        match self.versions.get(path) {
            Some(v) => format!("{}/{path}?v={v}", self.root),
            None => format!("{}/{path}", self.root),
        }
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

/// Fin d'un `.exe` qui porte ses assets : longueur du programme seul, place et longueur de
/// l'index (JSON : chemin → [début, longueur] dans le fichier), puis cette marque.
#[cfg(not(target_arch = "wasm32"))]
const PACK_MAGIC: &[u8; 8] = b"EW5PACK1";
#[cfg(not(target_arch = "wasm32"))]
const FOOTER: u64 = 32;

/// Assets rangés à la fin d'un `.exe`.
#[cfg(not(target_arch = "wasm32"))]
struct Pack {
    file: std::path::PathBuf,
    index: HashMap<String, [u64; 2]>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Pack {
    /// Les assets du `.exe` en cours, s'il en porte.
    fn open_exe() -> Option<Self> {
        let file = std::env::current_exe().ok()?;
        let (_, index) = read_footer(&file)?;
        Some(Self { file, index })
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        use std::io::{Read, Seek, SeekFrom};
        let &[start, len] = self.index.get(path).ok_or_else(|| format!("{path} : absent du .exe"))?;
        let err = |e: std::io::Error| format!("{path} : {e}");
        let mut f = std::fs::File::open(&self.file).map_err(err)?;
        f.seek(SeekFrom::Start(start)).map_err(err)?;
        let mut buf = vec![0; len as usize];
        f.read_exact(&mut buf).map_err(err)?;
        Ok(buf)
    }
}

/// Longueur du programme seul et index des assets, si le fichier en porte.
#[cfg(not(target_arch = "wasm32"))]
fn read_footer(file: &std::path::Path) -> Option<(u64, HashMap<String, [u64; 2]>)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(file).ok()?;
    if f.metadata().ok()?.len() < FOOTER {
        return None;
    }
    f.seek(SeekFrom::End(-(FOOTER as i64))).ok()?;
    let mut tail = [0u8; FOOTER as usize];
    f.read_exact(&mut tail).ok()?;
    if &tail[24..] != PACK_MAGIC {
        return None;
    }
    let num = |i: usize| u64::from_le_bytes(tail[i..i + 8].try_into().expect("8 octets"));
    let (exe_len, at, len) = (num(0), num(8), num(16));
    f.seek(SeekFrom::Start(at)).ok()?;
    let mut json = vec![0; len as usize];
    f.read_exact(&mut json).ok()?;
    Some((exe_len, serde_json::from_slice(&json).ok()?))
}

/// Écrit `out` : le programme `exe` suivi de tous les fichiers du dossier `dir` (les assets) et
/// de leur index. Renvoie le nombre de fichiers. Un `exe` qui porte déjà des assets n'est repris
/// que pour son programme.
#[cfg(not(target_arch = "wasm32"))]
pub fn pack_assets(exe: &std::path::Path, dir: &std::path::Path, out: &std::path::Path) -> std::io::Result<usize> {
    use std::io::{Read, Write};
    fn walk(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, files)?;
            } else {
                files.push(p);
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(dir, &mut files)?;
    files.sort();
    let exe_len = match read_footer(exe) {
        Some((n, _)) => n,
        None => std::fs::metadata(exe)?.len(),
    };
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut w = std::io::BufWriter::new(std::fs::File::create(out)?);
    std::io::copy(&mut std::fs::File::open(exe)?.take(exe_len), &mut w)?;
    let mut at = exe_len;
    let mut index: HashMap<String, [u64; 2]> = HashMap::new();
    for f in &files {
        let name = f
            .strip_prefix(dir)
            .expect("fichier du dossier")
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let len = std::io::copy(&mut std::fs::File::open(f)?, &mut w)?;
        index.insert(name, [at, len]);
        at += len;
    }
    let json = serde_json::to_vec(&index).map_err(std::io::Error::other)?;
    w.write_all(&json)?;
    for n in [exe_len, at, json.len() as u64] {
        w.write_all(&n.to_le_bytes())?;
    }
    w.write_all(PACK_MAGIC)?;
    w.flush()?;
    Ok(files.len())
}
