fn main() {
    let res = if std::env::var_os("CARGO_FEATURE_BABAOGUL").is_some() {
        "babaogul.res"
    } else {
        "negative.res"
    };
    println!("cargo:rerun-if-changed={res}");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg={}/{res}", env!("CARGO_MANIFEST_DIR"));
    }
}
