//! Icône du `.exe` Windows (`icon.ico`, faite depuis `games/ew5/art/icone.png`), dans ses
//! ressources : celle que montre l'Explorateur.

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icon.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icône du .exe : {e}");
        }
    }
}
