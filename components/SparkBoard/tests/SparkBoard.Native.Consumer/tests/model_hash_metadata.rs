//! CLR hash methods must not reappear in downstream model metadata.
use sparkboard_core_ui::{
    KeyComputeContextMetadata, KeyEvaluatorMetadata, SubtypeLayoutMapMetadata, SubtypeMetadata,
};
use spark_ui_base::metadata::MarkupTyped;
#[test]
fn reusable_model_metadata_does_not_export_clr_hash_contracts() {
    sparkboard_core_ui::register_types();
    for metadata in [
        KeyComputeContextMetadata::MARKUP,
        KeyEvaluatorMetadata::MARKUP,
        SubtypeMetadata::MARKUP,
        SubtypeLayoutMapMetadata::MARKUP,
    ] {
        assert!(
            metadata.find_methods("GetHashCode").next().is_none(),
            "{}",
            metadata.name
        );
        assert!(
            !metadata.constructors.is_empty(),
            "{} keeps native construction",
            metadata.name
        );
        assert!(
            !metadata.properties.is_empty(),
            "{} keeps keyboard configuration",
            metadata.name
        );
    }
}
