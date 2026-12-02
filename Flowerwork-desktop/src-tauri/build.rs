fn main() {
    // 在图标改动后重新生成 resource.lib 以更新 .exe 图标
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
