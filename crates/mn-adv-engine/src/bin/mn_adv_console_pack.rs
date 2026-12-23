use std::path::PathBuf;

fn main() {
    let output = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("build/console-bundle/mn_adv_bundle.json"));

    match mn_adv_engine::export_console_bundle_to_path(&output) {
        Ok(bundle) => {
            let total_scripts: usize = bundle.scripts.values().map(|m| m.len()).sum();
            let total_lines: usize = bundle
                .scripts
                .values()
                .flat_map(|m| m.values())
                .map(|s| s.lines.len())
                .sum();
            let non_plat_pts: u32 = bundle
                .trophies
                .iter()
                .filter(|t| t.trophy_grade != "platinum")
                .map(|t| t.trophy_points)
                .sum();
            let total_gs: u32 = bundle.trophies.iter().map(|t| t.gamerscore).sum();
            println!(
                "Exported console bundle to {}\n  locales: {}\n  scripts: {} ({} lines)\n  backgrounds: {}, characters: {}, audio: {}, sfx: {}\n  trophies: {} (non-platinum {} pts, gamerscore {}G)",
                output.display(),
                bundle.locales.len(),
                total_scripts,
                total_lines,
                bundle.assets.backgrounds.len(),
                bundle.assets.characters.len(),
                bundle.assets.audio.len(),
                bundle.assets.sfx.len(),
                bundle.trophies.len(),
                non_plat_pts,
                total_gs
            );
            if let Some(atlas) = &bundle.font_atlas {
                println!(
                    "  font atlas: {} ({}x{} {}, {} glyphs, {} pre-shaped Mongolian runs)",
                    atlas.file,
                    atlas.width,
                    atlas.height,
                    atlas.format,
                    atlas.glyphs.len(),
                    atlas.mongolian_runs.len()
                );
            }
        }
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    }
}
