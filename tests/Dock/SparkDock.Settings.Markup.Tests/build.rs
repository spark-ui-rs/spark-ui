//! Compiles settings markup independently of the docking UI assembly.
fn main() {
    spark_ui_build::Build::from_env()
        .type_system(spark_ui_build::TypeSystem::Model)
        .compile_xaml()
        .run();
}
