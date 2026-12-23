use std::path::PathBuf;

fn main() {
    let output = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("build/retro/free-demo.json"));

    match mn_adv_engine::console_export::export_retro_demo_to_path(&output) {
        Ok((ja_nodes, zh_nodes)) => {
            println!(
                "Exported retro demo graph (Ch.1-2): ja={} nodes, zh-Hans={} nodes -> {}",
                ja_nodes,
                zh_nodes,
                output.display()
            );
        }
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    }
}
