use bevy::{prelude::*, asset::{AssetApp, io::{AssetReader, AssetReaderError, PathStream, VecReader, AssetSourceBuilder, AssetSourceId}}};
use std::path::Path;
mod secret { include!(concat!(env!("OUT_DIR"),"/resource_key.rs")); }
pub fn initialize() {
    let path=std::env::current_exe().expect("executable path").parent().unwrap().join("resources.mnapak");
    mn_adv_asset_pack::initialize(&path,&secret::KEY).expect("Missing, damaged or incompatible resources.mnapak");
}
struct PackReader;
impl AssetReader for PackReader {
    async fn read<'a>(&'a self,path:&'a Path)->Result<VecReader,AssetReaderError> {
        mn_adv_asset_pack::read(path).map(VecReader::new).map_err(|e| {
            if e.kind()==std::io::ErrorKind::NotFound {AssetReaderError::NotFound(path.to_path_buf())} else {e.into()}
        })
    }
    async fn read_meta<'a>(&'a self,path:&'a Path)->Result<VecReader,AssetReaderError> {Err(AssetReaderError::NotFound(path.to_path_buf()))}
    async fn is_directory<'a>(&'a self,path:&'a Path)->Result<bool,AssetReaderError> {Ok(mn_adv_asset_pack::is_directory(path))}
    async fn read_directory<'a>(&'a self,path:&'a Path)->Result<Box<PathStream>,AssetReaderError> {
        if !mn_adv_asset_pack::is_directory(path) {return Err(AssetReaderError::NotFound(path.to_path_buf()));}
        let paths=mn_adv_asset_pack::directory(path)?;
        Ok(Box::new(bevy::tasks::futures_lite::stream::iter(paths)))
    }
}
pub fn register(app:&mut App) {
    app.register_asset_source(AssetSourceId::Default,AssetSourceBuilder::new(||Box::new(PackReader)));
}
