//! Build script: embeds the Windows executable icon resource on Windows.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.rc");

    // Compile on every target so `embed-resource` is always referenced; the crate
    // returns `CompilationResult::NotWindows` as a no-op outside Windows.
    match embed_resource::compile("assets/icon.rc", embed_resource::NONE) {
        embed_resource::CompilationResult::Ok | embed_resource::CompilationResult::NotWindows => {}
        other => panic!("failed to embed Windows icon resource: {other:?}"),
    }
}
