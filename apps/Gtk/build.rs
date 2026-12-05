use std::{env, path::PathBuf, process::Command};

fn main() {
    let manifest = "icons.gresource.xml";
    let logos = "../../assets/logo";
    println!("cargo:rerun-if-changed={manifest}");
    println!("cargo:rerun-if-changed={logos}");

    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icons.gresource");
    let status = Command::new("glib-compile-resources")
        .args([manifest, "--sourcedir", logos, "--target"])
        .arg(output)
        .status()
        .expect("glib-compile-resources is required to build the GTK application icons");
    assert!(
        status.success(),
        "could not compile the GTK application icons"
    );
}
