fn main() {
    let res = "negative.res";
    println!("cargo:rerun-if-changed={res}");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg={}/{res}", env!("CARGO_MANIFEST_DIR"));
    }
}
