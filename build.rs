fn main() {
    #[cfg(target_os = "windows")]
    {
        use embed_manifest::manifest::{ActiveCodePage, DpiAwareness, Setting, SupportedOS::*};
        use embed_manifest::{embed_manifest, new_manifest};

        let manifest = new_manifest("rmdvwr.MarkdownViewer")
            .supported_os(Windows7..=Windows10)
            .active_code_page(ActiveCodePage::Utf8)
            .dpi_awareness(DpiAwareness::PerMonitorV2)
            .long_path_aware(Setting::Enabled);

        if let Err(error) = embed_manifest(manifest) {
            println!("cargo:warning=failed to embed Windows manifest: {error}");
        }
    }

    println!("cargo:rerun-if-changed=build.rs");
}
