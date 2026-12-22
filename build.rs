const RESOURCE: &str = "assets/windows/vitreus.rc";

// MSVC accepts a raw .res on the link line, but other PE linkers accept a COFF
// archive. Keep the group icons even though no Rust symbol refers to them.
#[cfg(all(windows, target_env = "msvc"))]
fn msvc_icons() {
    use std::{env, path::PathBuf, process::Command};

    let target = env::var("TARGET").expect("Cargo target");
    let machine = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => "X86",
        Ok("x86_64") => "X64",
        Ok("aarch64") => "ARM64",
        arch => panic!("unsupported Windows resource architecture: {arch:?}"),
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    // Compile the resource with embed-resource's normal SDK and RC discovery, but
    // don't emit a raw link argument for any binary. On MSVC its output is vitreus.lib.
    embed_resource::compile_for(RESOURCE, std::iter::empty::<&str>(), embed_resource::NONE)
        .manifest_required()
        .unwrap();
    let mut lib = find_msvc_tools::find(&target, "lib.exe")
        .unwrap_or_else(|| Command::new("lib.exe"));
    let status = lib.current_dir(&out)
        .args(["/NOLOGO", "/Brepro", "/OUT:vitreus-icons.lib"])
        .arg(format!("/MACHINE:{machine}"))
        .arg("vitreus.lib")
        .status()
        .expect("run MSVC lib.exe to archive the viewer icons");
    assert!(status.success(), "archiving the viewer icons: {status}");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static:+whole-archive=vitreus-icons");
}

fn main() {
    println!("cargo:rerun-if-changed=assets/windows/vitreus.rc");
    println!("cargo:rerun-if-changed=assets/windows/vitreus.manifest.xml");
    println!("cargo:rerun-if-changed=assets/app/vitreus.ico");
    println!("cargo:rerun-if-changed=assets/app/vitreus-file.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        #[cfg(all(windows, target_env = "msvc"))]
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            return msvc_icons();
        }
        // Icon resource id 1 is what gpui loads for the window class.
        embed_resource::compile(RESOURCE, embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
