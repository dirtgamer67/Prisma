// Verhindert ein zusätzliches Konsolenfenster im Release-Build. NICHT ENTFERNEN!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Dieselbe .exe kann auch als Wächter laufen (siehe guard.rs).
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--guard-launcher") => prisma_lib::guard::run_launcher(&args[1..]),
        Some("--guard") => prisma_lib::guard::run_guard(&args[1..]),
        _ => prisma_lib::run(),
    }
}
