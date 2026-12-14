use super::{
    costume_scan::discover,
    costumes::{self, FIGHTERS},
    portrait, Temp,
};
use std::{env, fs, path::Path};
#[test]
fn sparse_and_split() {
    let t = Temp::new("costumes");
    t.put(
        "counts/ui/param/database/ui_chara_db.prcxml",
        r#"<list><struct index="1"><byte hash="color_num">31</byte></struct></list>"#,
    );
    t.put("counts/database/echo.json",r#"{"character_database_entries":[{"ui_chara_id":"ui_chara_other","clone_from_ui_chara_id":"ui_chara_mario","extra_index_maps":{"color_num":2,"color_start_index":10}},{"ui_chara_id":"ui_chara_luigi","color_num":9}]}"#);
    for c in [8, 10, 11, 23, 25, 30, 31, 99] {
        t.put(
            &format!("other/ui/replace/chara/chara_1/chara_1_mario_{c:02}.bntx"),
            "art",
        )
    }
    t.put(
        "other/ui/replace/chara/chara_1/chara_1_luigi_08.bntx",
        "art",
    );
    for c in [8, 10, 11, 21, 25, 30, 31, 99] {
        t.put(
            &format!("skins/fighter/mario/model/body/c{c:02}/a.nutexb"),
            "ok",
        )
    }
    t.put("disabled/fighter/mario/model/body/c23/model.numdlb", "ok");
    t.put("skins/fighter/luigi/model/body/c08/model.numdlb", "ok");
    t.put(
        "other/ui/replace_patch/chara/chara_4/chara_4_mario_30.bntx",
        "art",
    );
    t.put(
        "other/ui/replace/chara/chara_4/chara_4_mario_27.bntx",
        "orphan",
    );
    let v = discover(&t.0, |p| !p.ends_with("disabled"));
    let list = |slug: &str| &v[FIGHTERS.iter().position(|f| f.slug == slug).unwrap()];
    assert_eq!(
        list("mario")[8..].iter().map(|s| s.id).collect::<Vec<_>>(),
        [8, 25, 30]
    );
    assert!(list("mario").last().unwrap().image.is_some());
    assert_eq!(list("luigi").len(), 9);
}
#[test]
fn explicit_slot() {
    let t = Temp::new("explicit");
    t.put(
        "pack/config.json",
        r#"{"new-dir-infos":["fighter/mario/c09"]}"#,
    );
    for c in ["09", "10"] {
        t.put(
            &format!("pack/fighter/mario/model/body/c{c}/model.numdlb"),
            "ok",
        );
        t.put(
            &format!("pack/ui/replace/chara/chara_4/chara_4_mario_{c}.bntx"),
            "art",
        );
    }
    let v = discover(&t.0, |_| true);
    let a = &v[FIGHTERS.iter().position(|f| f.slug == "mario").unwrap()];
    assert_eq!(a.len(), 9);
    assert_eq!(a[8].id, 9);
}
#[test]
fn external_costume_inventory() {
    if let Some(root) = env::var_os("UMM_QA_STOCK") {
        let mut n = 0;
        for i in 0..FIGHTERS.len() {
            for c in 0..8 {
                let p = Path::new(&root).join(costumes::original(i, c).unwrap());
                let pic = portrait::from_disk(&p).unwrap_or_else(|| panic!("{}", p.display()));
                assert!(portrait::decode(&pic.bytes).is_some());
                n += 1;
            }
        }
        assert_eq!(n, 640);
    }
    if let Some(root) = env::var_os("UMM_TEST_MODS") {
        let data = discover(Path::new(&root), |_| true);
        let mut rows = serde_json::Map::new();
        for (fighter, v) in FIGHTERS.iter().zip(data) {
            let ids: Vec<_> = v.iter().map(|s| s.id).collect();
            let pictures: Vec<_> = v
                .iter()
                .filter(|s| s.image.as_deref().and_then(portrait::from_disk).is_some())
                .map(|s| s.id)
                .collect();
            rows.insert(
                fighter.slug.to_owned(),
                serde_json::json!({"ids":ids,"pictures":pictures}),
            );
        }
        if let Some(p) = env::var_os("UMM_COSTUME_OUTPUT") {
            fs::write(p, serde_json::to_vec(&rows).unwrap()).unwrap();
        }
    }
}
