use spark_ui_base::collections::SparkList;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, DirectProperty,
    DirectPropertyMetadata, Ref, SparkObject, SparkObjectImpl, SparkProperty,
};

/// Provides calculated values for use with the control theme or template of
/// the [`PipsPager`](crate::PipsPager).
#[repr(C)]
pub struct PipsPagerTemplateSettings {
    base: SparkObject,
    pips: SparkList<i32>,
}

spark_class!(PipsPagerTemplateSettings: SparkObject);
// The constructor is internal upstream: no default constructor is declared.
spark_class_info!(PipsPagerTemplateSettings {});

spark_ui_base::spark_impl_classes!(PipsPagerTemplateSettings: SparkObjectImpl);

spark_properties! {
    impl PipsPagerTemplateSettings {
        /// Defines the `Pips` property.
        pub fn pips_property() -> DirectProperty<PipsPagerTemplateSettings, SparkList<i32>> {
            SparkProperty::register_direct_with::<PipsPagerTemplateSettings, _>(
                "Pips",
                |o| o.pips(),
                None,
                DirectPropertyMetadata::new(None),
            )
        }
    }
}

impl PipsPagerTemplateSettings {
    /// Creates the settings. Only the pips pager creates them.
    pub(crate) fn new() -> Ref<Self> {
        instantiate(Self {
            base: SparkObject::construct(),
            pips: SparkList::new(),
        })
    }

    /// Gets the collection of pips indices.
    pub fn pips(&self) -> SparkList<i32> {
        self.pips.clone()
    }
}
