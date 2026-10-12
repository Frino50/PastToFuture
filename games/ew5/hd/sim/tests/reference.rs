//! La version Rust rejoue la bataille de référence de la version TypeScript et doit retrouver
//! la même empreinte d'état tous les 100 pas. La référence est écrite par
//! `pnpm --filter ew5-hd check:sim` dans tools/dist/reference.json (test ignoré sans elle), et
//! `__simReference()` en jeu télécharge celle d'une vraie bataille (à copier dans tools/dist/).

use ew5_sim::{Battle, Command, Setup};
use serde::Deserialize;

#[derive(Deserialize)]
struct Reference {
    setup: Setup,
    seed: u32,
    steps: u64,
    commands: Vec<Command>,
    checksums: Vec<u32>,
}

#[test]
fn same_battles_as_typescript() {
    // reference.json (pnpm check:sim) et les reference-<niveau>.json téléchargés en jeu
    // (__simReference) copiés dans tools/dist/
    let mut refs: Vec<(String, Reference)> = Vec::new();
    for entry in std::fs::read_dir("../tools/dist").into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !(name.starts_with("reference") && name.ends_with(".json")) {
            continue;
        }
        let text = std::fs::read_to_string(entry.path()).unwrap();
        let list: Vec<Reference> = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} illisible : {e}"));
        refs.extend(list.into_iter().enumerate().map(|(k, r)| (format!("{name} n° {}", k + 1), r)));
    }
    if refs.is_empty() {
        eprintln!("références absentes : lancer d'abord `pnpm --filter ew5-hd check:sim`");
        return;
    }
    refs.sort_by(|a, b| a.0.cmp(&b.0));
    for (n, r) in refs {
        let mut b = Battle::new(r.setup, r.seed);
        let mut c = 0;
        let mut sums = Vec::new();
        while b.steps < r.steps {
            while c < r.commands.len() && r.commands[c].step() <= b.steps {
                b.apply(&r.commands[c]);
                c += 1;
            }
            b.step();
            if b.steps.is_multiple_of(100) {
                sums.push(b.checksum());
            }
        }
        if let Some(k) = sums.iter().zip(&r.checksums).position(|(a, b)| a != b) {
            panic!(
                "{} : diverge entre les pas {} et {} ({} en Rust, {} en TypeScript)",
                n,
                k * 100,
                (k + 1) * 100,
                sums[k],
                r.checksums[k]
            );
        }
        assert_eq!(sums.len(), r.checksums.len());
        println!(
            "{} : {} empreintes identiques sur {} pas, {} ordres, {} unités vivantes",
            n,
            sums.len(),
            r.steps,
            c,
            b.alive()
        );
    }
}
