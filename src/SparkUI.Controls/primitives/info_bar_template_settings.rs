//! WinUI's `InfoBarTemplateSettings` (`controls/dev/InfoBar/InfoBarTemplateSettings.cpp`, `.h` and
//! `InfoBar.idl` of microsoft-ui-xaml, commit `7e4b0c2096be402f51cc8f7d203ebf67cff183d0`; MIT,
//! Copyright (c) Microsoft Corporation, see NOTICE.md).

use crate::IconElement;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties,
    spark_property, Ref, SparkObject, SparkObjectImpl, SparkProperty, StyledProperty,
};

/// The values the template of an [`InfoBar`](crate::InfoBar) binds to: the icon element created
/// from its `IconSource` (`TemplateSettings.IconElement`, the child of the `UserIconBox` of the
/// template). Each bar has its own.
#[repr(C)]
pub struct InfoBarTemplateSettings {
    base: SparkObject,
}

spark_class!(InfoBarTemplateSettings: SparkObject);
spark_class_info!(InfoBarTemplateSettings {
    new: InfoBarTemplateSettings::new,
    markup: { namespace: "SparkUI.Controls.Primitives" },
});
spark_impl_classes!(InfoBarTemplateSettings: SparkObjectImpl);

spark_properties! { impl InfoBarTemplateSettings {
    spark_property!(
        /// Defines the `IconElement` property: the icon element of the icon source of the bar.
        pub fn icon_element_property() -> StyledProperty<Option<Ref<IconElement>>> {
            SparkProperty::register::<InfoBarTemplateSettings, _>("IconElement", None)
        }
    );
} }

impl InfoBarTemplateSettings {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    /// Creates the settings of a bar.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets the icon element of the icon source of the bar.
    pub fn icon_element(&self) -> Option<Ref<IconElement>> {
        self.get_value(Self::icon_element_property())
    }

    /// Sets the icon element of the icon source of the bar.
    pub fn set_icon_element(&self, value: Option<Ref<IconElement>>) {
        self.set_value(Self::icon_element_property(), value);
    }
}
