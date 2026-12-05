//! The public paths the fixture states for its types.

spark_ui_base::spark_rust_paths! {
    classes: [
        crate::Border,
        crate::controls::grid::Grid,
    ],
    types: [crate::Dock],
    contracts: [crate::IBrush],
    generics: [(crate::Listed<::spark_ui_base::Ref<crate::Border>>, "fixture::Listed<::spark_ui_base::Ref<::fixture::Border>>")],
    generic_contracts: [],
}
