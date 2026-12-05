fn main() {
    if let Err(error) = spark_ui_designer_language::lsp::serve(
        std::io::BufReader::new(std::io::stdin()),
        std::io::stdout().lock(),
    ) {
        eprintln!("SparkUI XAML language server: {error}");
        std::process::exit(1);
    }
}
