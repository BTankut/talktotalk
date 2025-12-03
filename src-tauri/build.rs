fn main() {
    // Only run tauri build when GUI feature is enabled
    #[cfg(feature = "gui")]
    tauri_build::build();
}
