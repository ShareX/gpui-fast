// `crates/gpui_platform_windows/build.rs`, reading the resources from the crate's folder: this manifest is two folders
// away from it (see the comment at the top of `Cargo.toml`).
#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    // fast: windows-manifest-provided-by-host skips it for a host that embeds the manifest itself.

    #[cfg(all(
        feature = "windows-manifest",
        not(feature = "windows-manifest-provided-by-host")
    ))]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let resources = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/gpui_platform_windows/resources");
        println!("cargo::rerun-if-changed={}", resources.join("gpui.manifest.xml").display());
        println!("cargo::rerun-if-changed={}", resources.join("gpui.rc").display());
        embed_resource::compile(
            resources.join("gpui.rc"),
            embed_resource::ParamsIncludeDirs([&resources]),
        )
        .manifest_required()
        .unwrap();
    }
}
