#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("-V" | "--version") => {
            println!("mn-adv {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("-h" | "--help") => {
            println!(
                "mn-adv {}\n\
                 Mongolian Wind: Chongzheng Academy (Chapters 1-2 Demo)\n\
                 Powered by the open-source mn-adv Rust/Bevy ADV engine.\n\n\
                 Usage: mn-adv [OPTIONS]\n\n\
                 Options:\n\
                   -h, --help     Print help\n\
                   -V, --version  Print version",
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        _ => {}
    }
    mn_adv_engine::main();
}
