// The icon and the version resource of kirifiles-launcher.exe. It sits at the root of the install folder and of the portable zip as
// kirifiles.exe, so it shows the app's icon; its version resource says plainly that it is the launcher (Velopack's stub was given the
// app's own identity while packing, the shape antivirus engines flag).
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        resources();
    }
}

fn resources() {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ver = std::env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<u32> = ver.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    let commas = format!("{},{},{},0", n.first().unwrap_or(&0), n.get(1).unwrap_or(&0), n.get(2).unwrap_or(&0));
    let icon = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../rf-app/assets/kirifiles.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let icon = icon.display().to_string().replace('\\', "/");
    let rc = format!(
        "1 ICON \"{icon}\"\n1 VERSIONINFO\nFILEVERSION {commas}\nPRODUCTVERSION {commas}\nFILEOS 0x40004\nFILETYPE 0x1\nBEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904B0\"\n    BEGIN\n      VALUE \"CompanyName\", \"Kiri Files contributors\"\n      VALUE \"FileDescription\", \"kirifiles launcher\"\n      VALUE \"ProductName\", \"kirifiles\"\n      VALUE \"FileVersion\", \"{ver}\"\n      VALUE \"ProductVersion\", \"{ver}\"\n      VALUE \"OriginalFilename\", \"kirifiles-launcher.exe\"\n      VALUE \"LegalCopyright\", \"MIT License\"\n    END\n  END\n  BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x0409, 0x04B0\n  END\nEND\n"
    );
    let path = out.join("launcher.rc");
    std::fs::write(&path, rc).expect("write launcher.rc");
    embed_resource::compile_for(&path, ["kirifiles-launcher", "kirifiles-open"], embed_resource::NONE)
        .manifest_optional()
        .expect("embed the launcher's resources");
    // kirilook.exe: KiriLook's own icon and name, so Task Manager's startup list and the tray keep telling it from kirifiles
    let dl_icon = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../rf-app/assets/kirilook.ico");
    println!("cargo:rerun-if-changed={}", dl_icon.display());
    let dl_icon = dl_icon.display().to_string().replace('\\', "/");
    let dl = format!(
        "1 ICON \"{dl_icon}\"\n1 VERSIONINFO\nFILEVERSION {commas}\nPRODUCTVERSION {commas}\nFILEOS 0x40004\nFILETYPE 0x1\nBEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904B0\"\n    BEGIN\n      VALUE \"CompanyName\", \"Kiri Files contributors\"\n      VALUE \"FileDescription\", \"KiriLook\"\n      VALUE \"ProductName\", \"kirifiles\"\n      VALUE \"FileVersion\", \"{ver}\"\n      VALUE \"ProductVersion\", \"{ver}\"\n      VALUE \"OriginalFilename\", \"kirilook.exe\"\n      VALUE \"LegalCopyright\", \"MIT License\"\n    END\n  END\n  BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x0409, 0x04B0\n  END\nEND\n"
    );
    let dl_path = out.join("kirilook.rc");
    std::fs::write(&dl_path, dl).expect("write kirilook.rc");
    embed_resource::compile_for(&dl_path, ["kirilook"], embed_resource::NONE).manifest_optional().expect("embed KiriLook's resources");
}
