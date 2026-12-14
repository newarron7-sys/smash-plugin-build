use std::{fs::{self,File},io::{self,Write},path::Path};
use crate::extra_policy;
// Keep a recoverable previous file until the new file is durably written.
pub fn load(path:&Path)->Result<u32,String>{
    let backup=path.with_extension("toml.bak");
    let source=if path.exists(){path}else if backup.exists(){&backup}else{return Ok(0);};
    extra_policy::decode(&fs::read_to_string(source).map_err(|e|e.to_string())?)
}
pub fn save(path:&Path,bits:u32)->io::Result<()> {
    let temp=path.with_extension("toml.tmp");let backup=path.with_extension("toml.bak");
    let mut file=File::create(&temp)?;
    file.write_all(extra_policy::encode(bits).as_bytes())?;file.sync_all()?;drop(file);
    if path.exists(){
        if backup.exists(){fs::remove_file(&backup)?;}
        fs::rename(path,&backup)?;
    }
    if let Err(error)=fs::rename(&temp,path){
        if !path.exists() && backup.exists(){let _=fs::rename(&backup,path);}
        return Err(error);
    }
    Ok(())
}
#[cfg(test)] mod tests{
    use super::*;
    #[test] fn disk_persistence_backup_recovery_and_failed_write(){
        let root=std::env::temp_dir().join(format!("umm-extra-test-{}",std::process::id()));
        fs::create_dir_all(&root).unwrap();let path=root.join("extras.toml");
        save(&path,3).unwrap();assert_eq!(load(&path),Ok(3));
        save(&path,7).unwrap();assert_eq!(load(&path),Ok(7));
        fs::remove_file(&path).unwrap();assert_eq!(load(&path),Ok(3));
        assert!(save(&root.join("missing").join("extras.toml"),15).is_err());
        assert_eq!(load(&path),Ok(3));fs::remove_dir_all(&root).unwrap();
    }
}
