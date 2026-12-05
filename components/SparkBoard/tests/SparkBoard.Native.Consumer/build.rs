fn main() {
    let java = std::path::PathBuf::from(
        std::env::var_os("DEP_SPARKBOARD_CONTROLS_XAML_ANDROID_JAVA")
            .expect("library must export its Android Java asset root"),
    );
    assert!(java.join("org/sparkboard/controls/Haptics.java").is_file());
    println!("cargo::rerun-if-changed={}", java.display());

    spark_ui_build::Build::from_env()
        .type_system(spark_ui_build::TypeSystem::Model)
        .embed_assets(&["Runtime"])
        .compile_xaml()
        .run();
}
