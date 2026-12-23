//! Authenticated, indexed resource container. Plaintext is never written to disk.
//! A client-held key deters casual extraction; it is not a DRM/security boundary.
use aes_gcm::{Aes256Gcm, KeyInit, Nonce, aead::{Aead, Payload}};
use serde::Deserialize;
use std::{collections::BTreeMap, fs::File, io::{self, Read, Seek, SeekFrom}, path::{Path, PathBuf}, sync::OnceLock};
const MAGIC: &[u8; 8] = b"MNAPAK01";
const MAX_ENTRY: u64 = 256 * 1024 * 1024;
#[derive(Clone, Deserialize)]
struct Entry { offset: u64, length: u64, plain_length: u64, compressed: bool }
pub struct Archive { file: PathBuf, root: PathBuf, cipher: Aes256Gcm, entries: BTreeMap<String, Entry> }
fn invalid(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }
fn normalized(path: &Path) -> io::Result<String> {
    let raw = path.to_string_lossy().replace('\\', "/");
    if raw.starts_with('/') || raw.contains(':') { return Err(invalid("absolute asset path")); }
    let mut parts = Vec::new();
    for part in raw.split('/') {
        match part { "" | "." => (), ".." => return Err(invalid("asset path traversal")), _ => parts.push(part) }
    }
    Ok(parts.join("/"))
}
impl Archive {
    pub fn open(file: &Path, key: &[u8; 32]) -> io::Result<Self> {
        let file = if file.is_absolute() { file.to_path_buf() } else { std::env::current_dir()?.join(file) };
        let mut f = File::open(&file)?;
        let size = f.metadata()?.len();
        let mut header = [0u8; 36]; f.read_exact(&mut header)?;
        if &header[..8] != MAGIC { return Err(invalid("unsupported resource pack")); }
        let offset = u64::from_le_bytes(header[8..16].try_into().unwrap());
        let length = u64::from_le_bytes(header[16..24].try_into().unwrap());
        if offset < 36 || !(16..=16*1024*1024).contains(&length) || offset.checked_add(length) != Some(size) {
            return Err(invalid("invalid resource index bounds"));
        }
        f.seek(SeekFrom::Start(offset))?;
        let mut data = vec![0; length as usize]; f.read_exact(&mut data)?;
        let cipher = Aes256Gcm::new_from_slice(key).unwrap();
        let index = cipher.decrypt(Nonce::from_slice(&header[24..36]), Payload { msg: &data, aad: MAGIC })
            .map_err(|_| invalid("resource index authentication failed"))?;
        let entries: BTreeMap<String, Entry> = serde_json::from_slice(&index).map_err(|_| invalid("invalid resource index"))?;
        if entries.len() > 100_000 { return Err(invalid("resource index too large")); }
        for (name,e) in &entries {
            if normalized(Path::new(name))? != *name || name.is_empty() || e.offset < 36 || e.length < 28
                || e.length > MAX_ENTRY + 1024 || e.plain_length > MAX_ENTRY
                || e.offset.checked_add(e.length).is_none_or(|end| end > offset) {
                return Err(invalid("invalid resource entry bounds/path"));
            }
        }
        Ok(Self { root: file.parent().unwrap().to_path_buf(), file, cipher, entries })
    }
    fn key(&self,path: &Path) -> io::Result<String> {
        normalized(if path.is_absolute() { path.strip_prefix(&self.root).map_err(|_| invalid("asset outside pack root"))? } else { path })
    }
    pub fn read(&self,path: &Path) -> io::Result<Vec<u8>> {
        let name=self.key(path)?;
        let e=self.entries.get(&name).ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"asset absent from pack"))?;
        let mut f=File::open(&self.file)?; f.seek(SeekFrom::Start(e.offset))?;
        let mut data=vec![0;e.length as usize]; f.read_exact(&mut data)?;
        let decrypted=self.cipher.decrypt(Nonce::from_slice(&data[..12]), Payload {msg:&data[12..],aad:name.as_bytes()})
            .map_err(|_|invalid("resource authentication failed"))?;
        let plain=if e.compressed {
            let mut plain=Vec::new();
            flate2::read::ZlibDecoder::new(decrypted.as_slice()).take(e.plain_length+1).read_to_end(&mut plain)?; plain
        } else {decrypted};
        if plain.len() as u64!=e.plain_length {return Err(invalid("resource length mismatch"));}
        Ok(plain)
    }
    pub fn exists(&self,path:&Path)->bool {self.key(path).is_ok_and(|k|self.entries.contains_key(&k))}
    pub fn is_directory(&self,path:&Path)->bool {
        self.key(path).is_ok_and(|k| k.is_empty() || self.entries.keys().any(|s|s.starts_with(&(k.clone()+"/"))))
    }
    pub fn directory(&self,path:&Path)->io::Result<Vec<PathBuf>> {
        let k=self.key(path)?; let prefix=if k.is_empty(){k}else{k+"/"};
        let mut out=std::collections::BTreeSet::new();
        for name in self.entries.keys().filter(|n|n.starts_with(&prefix)) {
            let part=name[prefix.len()..].split('/').next().unwrap(); out.insert(PathBuf::from(format!("{prefix}{part}")));
        }
        Ok(out.into_iter().collect())
    }
}
static PACK: OnceLock<Archive> = OnceLock::new();
pub fn initialize(file:&Path,key:&[u8;32])->io::Result<()> {
    PACK.set(Archive::open(file,key)?).map_err(|_|invalid("resource pack initialized twice"))
}
pub fn read(path:&Path)->io::Result<Vec<u8>> { match PACK.get(){Some(p)=>p.read(path),None=>std::fs::read(path)} }
pub fn exists(path:&Path)->bool {match PACK.get(){Some(p)=>p.exists(path),None=>path.is_file()}}
pub fn is_directory(path:&Path)->bool {match PACK.get(){Some(p)=>p.is_directory(path),None=>path.is_dir()}}
pub fn directory(path:&Path)->io::Result<Vec<PathBuf>> {PACK.get().ok_or_else(||invalid("pack not initialized"))?.directory(path)}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(path:&Path)->[u8;32] {
        let key=[42;32];let cipher=Aes256Gcm::new_from_slice(&key).unwrap();
        let nonce=[1;12];let name="Assets/测试.txt";
        let ct=cipher.encrypt(Nonce::from_slice(&nonce),Payload{msg:b"hello encrypted",aad:name.as_bytes()}).unwrap();
        let length=12+ct.len();let offset=36+length;
        let index=serde_json::to_vec(&serde_json::json!({name:{"offset":36,"length":length,"plain_length":15,"compressed":false}})).unwrap();
        let ni=[2;12];let ci=cipher.encrypt(Nonce::from_slice(&ni),Payload{msg:&index,aad:MAGIC}).unwrap();
        let mut b=MAGIC.to_vec();b.extend((offset as u64).to_le_bytes());b.extend((ci.len() as u64).to_le_bytes());b.extend(ni);b.extend(nonce);b.extend(ct);b.extend(ci);
        std::fs::write(path,b).unwrap();key
    }
    #[test]
    fn roundtrip_unicode_paths_tamper_wrong_key_and_traversal() {
        let p=std::env::temp_dir().join(format!("mn-adv-pack-test-{}.pak",std::process::id()));let key=fixture(&p);
        let a=Archive::open(&p,&key).unwrap();assert_eq!(a.read(Path::new("Assets/测试.txt")).unwrap(),b"hello encrypted");
        assert!(a.is_directory(Path::new("Assets")));assert!(a.read(Path::new("../Assets/测试.txt")).is_err());
        assert!(Archive::open(&p,&[0;32]).is_err());
        let mut bytes=std::fs::read(&p).unwrap();bytes[50]^=1;std::fs::write(&p,&bytes).unwrap();
        assert!(Archive::open(&p,&key).unwrap().read(Path::new("Assets/测试.txt")).is_err());
        bytes[50]^=1;let last=bytes.len()-1;bytes[last]^=1;std::fs::write(&p,&bytes).unwrap();assert!(Archive::open(&p,&key).is_err());
        std::fs::remove_file(p).unwrap();
    }
}
