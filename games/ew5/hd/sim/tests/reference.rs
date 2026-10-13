//! La version Rust rejoue la bataille de référence de la version TypeScript et doit retrouver
//! la même empreinte d'état tous les 100 pas. Les références, gardées dans git (`references/`),
//! ont été écrites par `pnpm --filter ew5-hd check:sim` (reference.json, reference-real.json) ;
//! `__simReference()` en jeu télécharge celle d'une vraie bataille (à copier dans references/).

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

/// Même empreinte que `EventLog` de tools/sim-check.ts.
fn events_fingerprint(events: &[Event]) -> u32 {
    let mut bytes = Vec::new();
    for e in events {
        let (kind, text, nums) = match e {
            Event::Sound(name, v, x) => (0u8, name, vec![*v, *x]),
            Event::Text(t, style, x, y) => (1u8, t, vec![*style, *x, *y]),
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

#[test]
fn same_battles_as_typescript() {
    // reference.json (pnpm check:sim) et les reference-<niveau>.json téléchargés en jeu
    // (__simReference) copiés dans references/
    let mut refs: Vec<(String, Reference)> = Vec::new();
    for entry in std::fs::read_dir("../references").into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !(name.starts_with("reference") && name.ends_with(".json")) {
            continue;
        }
        let text = std::fs::read_to_string(entry.path()).unwrap();
        let list: Vec<Reference> = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} illisible : {e}"));
        refs.extend(list.into_iter().enumerate().map(|(k, r)| (format!("{name} n° {}", k + 1), r)));
    }
    // sans références, le test ne vérifierait rien : c'est une erreur
    assert!(!refs.is_empty(), "références absentes dans references/");
    refs.sort_by(|a, b| a.0.cmp(&b.0));
    for (n, r) in refs {
        let mut b = Battle::new(r.setup, r.seed);
        let mut c = 0;
        let mut sums = Vec::new();
        let mut event_sums = Vec::new();
        let mut event_count = 0;
        while b.steps < r.steps {
            while c < r.commands.len() && r.commands[c].step() <= b.steps {
                b.apply(&r.commands[c]);
                c += 1;
            }
            b.step();
            if b.steps.is_multiple_of(100) {
                sums.push(b.checksum());
                let events = b.take_events();
                event_count += events.len();
                event_sums.push(events_fingerprint(&events));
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
        if let Some(k) = event_sums.iter().zip(&r.events).position(|(a, b)| a != b) {
            panic!("{} : sons ou textes différents entre les pas {} et {}", n, k * 100, (k + 1) * 100);
        }
        println!(
            "{} : {} empreintes identiques sur {} pas, {} ordres, {} sons et textes, {} unités vivantes",
            n,
            sums.len(),
            r.steps,
            c,
            event_count,
            b.alive()
        );
    }
}
