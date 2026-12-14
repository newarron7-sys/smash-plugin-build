use super::{discovery::hash, stage_art, stage_policy::*, stage_scan::discover, Temp};
use std::{fs, path::PathBuf};
#[test]
fn empty_stock() {
    let t = Temp::new("stock");
    assert_eq!(discover(&t.0, |_| true, true).len(), 115);
}
#[test]
fn custom_without_pack() {
    let t = Temp::new("different");
    t.put("A/ui/param/database/ui_stage_db.prcxml",r#"<struct><list hash="db_root"><struct index="910"><hash40 hash="ui_stage_id">ui_stage_alpine</hash40><string hash="name_id">Alpine</string><hash40 hash="stage_place_id">battlefield</hash40><int hash="disp_order">301</int></struct></list></struct>"#);
    t.put("B/database/routes.json",r#"{"stage_resource_redirection_entries":{"battlefield":[{"ui_stage_id":"ui_stage_alpine","resources":{"normal":{"stage_load_group_hash":"stage/snow/normal"}}}]}}"#);
    t.put(
        "B/ui/message/msg_name+us_en.xmsbt",
        r#"<xmsbt><entry label="nam_stg1_alpine"><text>Sky &amp; Snow</text></entry></xmsbt>"#,
    );
    t.put(
        "A/ui/replace/stage/stage_2/stage_2_alpine.bntx",
        "bad texture",
    );
    let list = discover(&t.0, |_| true, true);
    assert_eq!(list.len(), 116);
    let row = &list[115];
    assert_eq!(row.title, "Sky & Snow");
    assert_eq!(row.group, hash("stage/snow/normal"));
    assert_eq!(row.kind, 0);
    assert!(stage_art::load(row.art.as_ref().unwrap()).is_none());
    assert_eq!(discover(&t.0, |_| true, false).len(), 115);
    assert_eq!(discover(&t.0, |p| !p.ends_with("B"), true).len(), 115);
    fs::remove_file(t.0.join("A/ui/param/database/ui_stage_db.prcxml")).unwrap();
    assert_eq!(discover(&t.0, |_| true, true).len(), 115);
}
#[test]
fn clones_conflicts_hidden_and_bad_data() {
    let t = Temp::new("clones");
    t.put("Other/database/pack.json",r#"{"stage_database_entries":[
 {"ui_stage_id":"ui_stage_mid","clone_from_ui_stage_id":"ui_stage_end"},
 {"ui_stage_id":"ui_stage_one","clone_from_ui_stage_id":"ui_stage_mid","name_id":"new_world","disp_order":333},
 {"ui_stage_id":"ui_stage_hidden","clone_from_ui_stage_id":"ui_stage_end","can_select":false},
 {"ui_stage_id":"ui_stage_bad","clone_from_ui_stage_id":"ui_stage_bad"},
 {"ui_stage_id":"ui_stage_conflict","clone_from_ui_stage_id":"ui_stage_end"}],
 "stage_resource_redirection_entries":{"end":[
 {"ui_stage_id":"ui_stage_one","resources":{"normal":{"stage_load_group_hash":"0x1234"}}},
 {"ui_stage_id":"ui_stage_bad","resources":{"normal":{"stage_load_group_hash":"stage/bad/normal"}}},
 {"ui_stage_id":"ui_stage_hidden","resources":{"normal":{"stage_load_group_hash":"stage/hidden/normal"}}},
 {"ui_stage_id":"ui_stage_conflict","resources":{"normal":{"stage_load_group_hash":"stage/a/normal"}}},
 {"ui_stage_id":"ui_stage_conflict","resources":{"normal":{"stage_load_group_hash":"stage/b/normal"}}}
 ]}}"#);
    t.put("Other/database/bad.json", "{stage_database_entries");
    t.put("Other/ui/message/msg_name.xmsbt", "<!DOCTYPE a>");
    let v = discover(&t.0, |_| true, true);
    assert_eq!(v.len(), 116);
    assert_eq!(
        (&*v[115].title, v[115].kind, v[115].group),
        ("new world", 3, 0x1234)
    );
}
#[test]
fn optional_stage_pack() {
    let Some(path) = std::env::var_os("UMM_TEST_MODS") else {
        return;
    };
    let v = discover(&PathBuf::from(path), |_| true, true);
    let mut art = 0;
    let rows=v.iter().map(|s|{
    let ok=s.art.as_deref().and_then(stage_art::load).is_some();
    if ok{art+=1;}
    serde_json::json!({"title":s.title,"uid":s.uid,"kind":s.kind,"group":s.group,"art":ok,"stock":s.stock})
 }).collect::<Vec<_>>();
    println!("{} stages with {} replacement previews", v.len(), art);
    if let Some(path) = std::env::var_os("UMM_STAGE_OUTPUT") {
        fs::write(path, serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
    }
}
