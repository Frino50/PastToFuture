//! `ew5-pack <epicwar5.exe> <dossier des assets> <sortie.exe>` : le jeu en un seul fichier, les assets
//! rangés à la fin du `.exe` (voir `assets.rs`). Lancé par `pnpm ew5-rust:exe`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [exe, dir, out] = args.as_slice() else {
        eprintln!("usage : ew5-pack <epicwar5.exe> <dossier des assets> <sortie.exe>");
        std::process::exit(2);
    };
    match ew5::assets::pack_assets(exe.as_ref(), dir.as_ref(), out.as_ref()) {
        Ok(n) => {
            let size = std::fs::metadata(out).map_or(0, |m| m.len());
            println!("{out} : le jeu et ses {n} fichiers, {} Mo", size / 1_000_000);
        }
        Err(e) => {
            eprintln!("{out} : {e}");
            std::process::exit(1);
        }
    }
}
