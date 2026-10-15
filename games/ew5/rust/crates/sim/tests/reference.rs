//! La version Rust rejoue la bataille de référence de la version TypeScript et doit retrouver
//! la même empreinte d'état tous les 100 pas. Les références (`references/reference*.json`) ont
//! été écrites par la version TypeScript avant sa suppression, et sont gardées dans git. Après un
//! correctif voulu qui change le déroulement des batailles, leurs empreintes se réécrivent avec
//! `EW5_WRITE_REFERENCES=1 cargo test -p ew5-sim --test reference`.

use ew5_sim::battle::Event;
use ew5_sim::{fingerprint, Battle, Command, Setup};
use serde::Deserialize;

#[derive(Deserialize)]
struct Reference {
    setup: Setup,
    seed: u32,
    steps: u64,
    commands: Vec<Command>,
    checksums: Vec<u32>,
    /// empreinte des sons et textes émis, tous les 100 pas (absente des références téléchargées en jeu)
    #[serde(default)]
    events: Vec<u32>,
}

/// Même empreinte que celle des références (`EventLog` de la version TypeScript).
fn events_fingerprint(events: &[Event]) -> u32 {
    let mut bytes = Vec::new();
    for e in events {
        let (kind, text, nums) = match e {
            Event::Sound(name, v, x) => (0u8, name, vec![*v, *x]),
            Event::Text(t, style, x, y) => (1u8, t, vec![*style, *x, *y]),
            // règle ajoutée après la version TypeScript, absente des références
            Event::Emerge(_) => continue,
        };
        bytes.push(kind);
        bytes.extend_from_slice(text.as_bytes());
        bytes.push(0);
        for n in nums {
            bytes.extend_from_slice(&n.to_le_bytes());
        }
    }
    fingerprint([bytes.as_slice()])
}

struct Run {
    sums: Vec<u32>,
    event_sums: Vec<u32>,
    commands: usize,
    events: usize,
    alive: u32,
}

fn replay(r: &Reference) -> Run {
    let mut b = Battle::new(r.setup.clone(), r.seed);
    let mut run = Run { sums: Vec::new(), event_sums: Vec::new(), commands: 0, events: 0, alive: 0 };
    while b.steps < r.steps {
        while run.commands < r.commands.len() && r.commands[run.commands].step() <= b.steps {
            b.apply(&r.commands[run.commands]);
            run.commands += 1;
        }
        b.step();
        if b.steps.is_multiple_of(100) {
            run.sums.push(b.checksum());
            let events = b.take_events();
            run.events += events.len();
            run.event_sums.push(events_fingerprint(&events));
        }
    }
    run.alive = b.alive();
    run
}

/// tous les reference*.json de references/, triés par nom
fn reference_files() -> Vec<(String, std::path::PathBuf)> {
    let mut files: Vec<_> = std::fs::read_dir("../../references")
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
        .filter(|(name, _)| name.starts_with("reference") && name.ends_with(".json"))
        .collect();
    files.sort();
    files
}

#[test]
fn same_battles_as_typescript() {
    // EW5_WRITE_REFERENCES=1 : réécrit les empreintes à partir de la version Rust (après un
    // correctif voulu qui change le déroulement des batailles), avec les mêmes réglages et ordres
    if std::env::var_os("EW5_WRITE_REFERENCES").is_some() {
        for (name, path) in reference_files() {
            let text = std::fs::read_to_string(&path).unwrap();
            let refs: Vec<Reference> = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} illisible : {e}"));
            let mut raw: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
            for (r, v) in refs.iter().zip(raw.iter_mut()) {
                let run = replay(r);
                v["checksums"] = run.sums.into();
                if v.get("events").is_some() {
                    v["events"] = run.event_sums.into();
                }
            }
            std::fs::write(&path, serde_json::to_string(&raw).unwrap()).unwrap();
            println!("{name} : {} batailles réécrites", refs.len());
        }
        return;
    }
    let mut refs: Vec<(String, Reference)> = Vec::new();
    for (name, path) in reference_files() {
        let text = std::fs::read_to_string(path).unwrap();
        let list: Vec<Reference> = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} illisible : {e}"));
        refs.extend(list.into_iter().enumerate().map(|(k, r)| (format!("{name} n° {}", k + 1), r)));
    }
    // sans références, le test ne vérifierait rien : c'est une erreur
    assert!(!refs.is_empty(), "références absentes dans references/");
    for (n, r) in refs {
        let run = replay(&r);
        if let Some(k) = run.sums.iter().zip(&r.checksums).position(|(a, b)| a != b) {
            panic!(
                "{} : diverge entre les pas {} et {} ({} en Rust, {} dans la référence)",
                n,
                k * 100,
                (k + 1) * 100,
                run.sums[k],
                r.checksums[k]
            );
        }
        assert_eq!(run.sums.len(), r.checksums.len());
        if let Some(k) = run.event_sums.iter().zip(&r.events).position(|(a, b)| a != b) {
            panic!("{} : sons ou textes différents entre les pas {} et {}", n, k * 100, (k + 1) * 100);
        }
        println!(
            "{} : {} empreintes identiques sur {} pas, {} ordres, {} sons et textes, {} unités vivantes",
            n,
            run.sums.len(),
            r.steps,
            run.commands,
            run.events,
            run.alive
        );
    }
}
