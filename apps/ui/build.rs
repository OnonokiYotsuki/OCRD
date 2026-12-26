fn main() {
    let v = |k: &str| std::env::var(k).unwrap_or_default();
    let defs = [
        format!("OCRD_MAJOR={}", v("CARGO_PKG_VERSION_MAJOR")),
        format!("OCRD_MINOR={}", v("CARGO_PKG_VERSION_MINOR")),
        format!("OCRD_PATCH={}", v("CARGO_PKG_VERSION_PATCH")),
        format!("OCRD_VERSION=\"{}\"", v("CARGO_PKG_VERSION")),
    ];
    println!("cargo:rerun-if-changed=../../assets");
    embed_resource::compile("../../assets/ocrd.rc", &defs).manifest_required().expect("resources");
}
