//! Compiles the source splitter theme and exports library class metadata.
fn main() {
    spark_ui_build::Build::from_env()
        .type_system(spark_ui_build::TypeSystem::Model)
        .compile_xaml()
        .run();
}
