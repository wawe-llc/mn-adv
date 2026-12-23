macro_rules! game_asset_bytes {
    ($virtual:literal, $source:literal) => {{
        #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
        { static DATA: std::sync::LazyLock<Vec<u8>>=std::sync::LazyLock::new(||
            mn_adv_asset_pack::read(std::path::Path::new($virtual)).expect("required packed asset")); DATA.as_slice() }
        #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
        { include_bytes!($source) }
    }};
}
macro_rules! game_asset_text {
    ($virtual:literal, $source:literal) => {{
        std::str::from_utf8(game_asset_bytes!($virtual,$source)).expect("UTF-8 resource")
    }};
}

