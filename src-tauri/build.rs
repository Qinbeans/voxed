fn main() {
    // Tauri embeds the built frontend, and refuses to compile when the folder is missing. This
    // lets the Rust checks run without building the frontend first.
    if let Err(error) = std::fs::create_dir_all("../build") {
        println!("cargo::warning=cannot create ../build: {error}");
    }
    tauri_build::build();
}
