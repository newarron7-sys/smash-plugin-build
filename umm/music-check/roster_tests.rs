use super::{costume_scan, costumes::FIGHTERS, discovery::hash, movesets::*, portrait, Temp};
use std::{env, fs, path::Path};
fn add(t: &Temp, slug: &str, color: u8) {
    for n in [2, 4] {
        t.put(
            &format!("UI/ui/replace/chara/chara_{n}/chara_{n}_{slug}_{color:02}.bntx"),
            "pic",
        );
    }
}
fn body(t: &Temp, c: u8) {
    for ext in ["numdlb", "numshb"] {
        t.put(
            &format!("Model/fighter/mario/model/body/c{c:02}/model.{ext}"),
            "model",
        );
    }
}
#[test]
fn live_filter() {
    let t = Temp::new("registered");
    for c in 0..5 {
        add(&t, "guest", c);
    }
    add(&t, "guest_alt", 0);
    body(&t, 103);
    body(&t, 105);
    body(&t, 108);
    t.put(
        "UI/ui/message/msg_name.xmsbt",
        r#"<xmsbt><entry label="nam_chr0_00_guest"><text>My Guest</text></entry></xmsbt>"#,
    );
    let (v, inv) = costume_scan::scan(&t.0, |_| true);
    let base = FIGHTERS.iter().position(|f| f.slug == "mario").unwrap();
    assert_eq!(v[base].len(), 8);
    let route = Mapping {
        base,
        start: 103,
        count: 5,
    };
    assert!(assemble(&inv, hash, |_| None).is_empty());
    let out = assemble(&inv, hash, |key| {
        (key == TAG | hash("ui_chara_guest")).then_some(route)
    });
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].title, "My Guest");
    assert_eq!(
        out[0].slots.iter().map(|s| s.id).collect::<Vec<_>>(),
        [103, 105]
    );
    assert!(out[0].reason.is_none());
    let alt = assemble(&inv, hash, |_| Some(route));
    assert!(alt.iter().all(|f| f.reason.is_some()));
    let (_, disabled) = costume_scan::scan(&t.0, |p| !p.ends_with("Model"));
    assert!(assemble(&disabled, hash, |_| Some(route))
        .iter()
        .all(|f| f.reason.is_some()));
}
#[test]
fn navigation() {
    for n in 1..165 {
        for start in [0, 80] {
            let r = start..start + n;
            for i in r.clone() {
                for (x, y, p) in [
                    (0, 0, -1),
                    (0, 0, 1),
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                ] {
                    assert!(r.contains(&navigate(r.clone(), i, x, y, p)));
                }
            }
        }
    }
}
#[test]
fn optional_real_art() {
    let (Some(root), Some(output)) = (env::var_os("UMM_TEST_MODS"), env::var_os("UMM_REPORT"))
    else {
        return;
    };
    let (_, inv) = costume_scan::scan(Path::new(&root), |_| true);
    let found = assemble(&inv, hash, |key| {
        marked(&inv, key, hash).or_else(|| declared(&inv, key, hash))
    });
    let mut report = Vec::new();
    for f in found {
        let icon = f.icon.as_deref().and_then(portrait::from_disk).is_some();
        let previews = f
            .slots
            .iter()
            .all(|s| s.image.as_deref().and_then(portrait::from_disk).is_some());
        report.push(serde_json::json!([
            f.title,
            FIGHTERS[f.route.base].slug,
            f.route.start,
            f.slots.len(),
            f.reason,
            icon,
            previews,
            if marked(&inv, f.key, hash).is_some() {
                "marker"
            } else {
                "database"
            }
        ]));
    }
    fs::write(output, serde_json::to_vec(&report).unwrap()).unwrap();
}

#[test]
fn explicit_registration() {
    let t = Temp::new("declared");
    let record = r#"{"character_database_entries":[{"ui_chara_id":"ui_chara_testguest","clone_from_ui_chara_id":"ui_chara_mario","extra_index_maps":{"color_start_index":125,"color_num":1}}]}"#;
    t.put("main/database/guest.json", record);
    let (_, inv) = costume_scan::scan(&t.0, |_| true);
    let id = TAG | hash("ui_chara_testguest");
    assert_eq!(declared(&inv, id, hash).unwrap().start, 125);
    assert!(declared(&inv, id + 1, hash).is_none());
    t.put("second/database/guest.json", &record.replace("125", "120"));
    let (_, inv) = costume_scan::scan(&t.0, |_| true);
    assert!(declared(&inv, id, hash).is_none());
}

#[test]
fn plugin_without_json() {
    let t = Temp::new("markers");
    for (c, local) in [(103, 0), (105, 2)] {
        body(&t, c);
        add(&t, "guest", local);
        t.put(
            &format!("Model/fighter/mario/model/body/c{c:02}/guest.marker"),
            "",
        );
    }
    body(&t, 104);
    add(&t, "guest", 1);
    add(&t, "guest_form", 0);
    let (_, inv) = costume_scan::scan(&t.0, |_| true);
    assert!(declared(&inv, TAG | hash("ui_chara_guest"), hash).is_none());
    let found = assemble(&inv, hash, |key| marked(&inv, key, hash));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Guest");
    assert_eq!(
        found[0].slots.iter().map(|s| s.id).collect::<Vec<_>>(),
        vec![103, 105]
    );
    assert!(found[0].reason.is_none());
    let offline = assemble(&inv, hash, |_| None);
    assert!(offline[0].reason.is_some());
    let (_, disabled) = costume_scan::scan(&t.0, |p| !p.ends_with("Model"));
    assert!(assemble(&disabled, hash, |key| marked(&disabled, key, hash)).is_empty());
}
#[test]
fn named_marker() {
    let t = Temp::new("label_marker");
    body(&t, 112);
    add(&t, "guest", 0);
    add(&t, "dummy", 0);
    t.put("Model/fighter/mario/model/body/c112/first.last", "");
    t.put(
        "UI/ui/message/msg_name.xmsbt",
        r#"<xmsbt><entry label="nam_chr0_00_guest"><text>First Last</text></entry></xmsbt>"#,
    );
    let (_, inv) = costume_scan::scan(&t.0, |_| true);
    let found = assemble(&inv, hash, |key| marked(&inv, key, hash));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "First Last");
    t.put(
        "More/ui/message/msg_name.xmsbt",
        r#"<xmsbt><entry label="nam_chr0_00_dummy"><text>First Last</text></entry></xmsbt>"#,
    );
    let (_, inv) = costume_scan::scan(&t.0, |_| true);
    assert!(assemble(&inv, hash, |key| marked(&inv, key, hash)).is_empty());
}
