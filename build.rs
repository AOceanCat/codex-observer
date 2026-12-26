fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap()!="windows"{return}
    let root=std::path::PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
    let rc=std::fs::read_dir(root).unwrap().flatten().map(|d|d.path().join("x64/rc.exe")).filter(|p|p.is_file()).max().expect("Windows SDK");
    let res=std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("app.res");
    assert!(std::process::Command::new(rc).args(["/nologo","/fo"]).arg(&res).arg("app.rc").status().unwrap().success());
    println!("cargo:rustc-link-arg={}",res.display());
}
