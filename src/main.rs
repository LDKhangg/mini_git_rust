use sha1::{Digest, Sha1};
use std::{
    env::{self},
    error::Error,
    ffi::OsStr,
    fs::{self, File},
    io::{ErrorKind, Write},
    path::Path,
};
fn main() -> Result<(), Box<dyn Error>> {
    let agrs: Vec<String> = std::env::args().collect();
    let cmd: Vec<&str> = agrs.iter().skip(1).map(|c| c.as_str()).collect();
    match cmd.as_slice() {
        ["init"] => {
            env::current_dir()?;
            let root = Path::new(".mgit");
            match fs::create_dir(root) {
                Ok(()) => {}
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    return Err(".mgit already exist".into());
                }
                Err(e) => return Err(e.into()),
            };
            fs::create_dir_all(root.join("objects"))?;
            fs::create_dir_all(root.join("refs/heads"))?;
            match File::create_new(root.join("HEAD")) {
                Ok(f) => {
                    let mut f = f;
                    f.write_all("ref: refs/heads/main".as_bytes())?;
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    return Err(".mgit already exist".into());
                }
                Err(e) => return Err(e.into()),
            }
        }
        ["add", "."] => {
            let curr_dir = env::current_dir().unwrap();
            if !is_mgit_dir(curr_dir.into()) {}
        }
        ["add", files @ ..] => {
            if files.is_empty() {
                return Err("nothing specified".into());
            }
            //todo scan from files and hash -> save to objects/
        }
        _ => eprintln!("usage: mgit <init|hash-object <file>|commit -m <msg>>"),
    }
    Ok(())
}

fn hash_object_key(kind: &str, content: &[u8]) -> String {
    String::from("hello")
}

fn is_mgit_dir(curr_dir: &Path) -> bool {
    curr_dir.join(".mgit").is_dir()
}

fn store_object(
    path: &Path,
    hash_key: &String,
    write_content: &[u8],
) -> Result<(), Box<dyn Error>> {
    Ok(())
}

fn dfs(dir: &Path) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if is_mgit_dir(&path) {
            continue;
        }
        if path.is_dir() {
            dfs(&path)?;
        } else {
            let content = fs::read(&path)?;
            let hash = hash_object_key("blob", &content);
            store_object(Path::new(".mgit"), &hash, &content)?;
        }
    }
    Ok(())
}
