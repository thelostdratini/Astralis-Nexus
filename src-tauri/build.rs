fn main() {
    // celulares novos usam páginas de memória de 16 KB
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") { println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384"); }
    tauri_build::build()
}
