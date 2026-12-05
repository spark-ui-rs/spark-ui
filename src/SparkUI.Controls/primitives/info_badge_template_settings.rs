//! WinUI's `InfoBadgeTemplateSettings` (`controls/dev/InfoBadge/InfoBadgeTemplateSettings.cpp`,
//! `.h` and `InfoBadge.idl` of microsoft-ui-xaml, commit `7e4b0c2096be402f51cc8f7d203ebf67cff183d0`;
//! MIT, Copyright (c) Microsoft Corporation, see NOTICE.md).

use crate::IconElement;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties,
    spark_property, CornerRadius, Ref, SparkObject, SparkObjectImpl, SparkProperty, StyledProperty,
};

/// The values the template of an [`InfoBadge`](crate::InfoBadge) binds to: the corner radius of
/// the badge (half its height unless the badge has a local `CornerRadius`) and the icon element
/// created from its `IconSource`. Each badge has its own.
#[repr(C)]
pub struct InfoBadgeTemplateSettings {
    base: SparkObject,
}

spark_class!(InfoBadgeTemplateSettings: SparkObject);
spark_class_info!(InfoBadgeTemplateSettings {
    new: InfoBadgeTemplateSettings::new,
    markup: { namespace: "SparkUI.Controls.Primitives" },
});
spark_impl_classes!(InfoBadgeTemplateSettings: SparkObjectImpl);

spark_properties! { impl InfoBadgeTemplateSettings {
    spark_property!(
        /// Defines the `InfoBadgeCornerRadius` property: the corner radius of the badge.
        pub fn info_badge_corner_radius_property() -> StyledProperty<CornerRadius> {
            SparkProperty::register::<InfoBadgeTemplateSettings, _>("InfoBadgeCornerRadius", CornerRadius::default())
        }
    );

    spark_property!(
        /// Defines the `IconElement` property: the icon element of the icon source of the badge.
        pub fn icon_element_property() -> StyledProperty<Option<Ref<IconElement>>> {
            SparkProperty::register::<InfoBadgeTemplateSettings, _>("IconElement", None)
        }
    );
} }

impl InfoBadgeTemplateSettings {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    /// Creates the settings of a badge.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets the corner radius of the badge.
    pub fn info_badge_corner_radius(&self) -> CornerRadius {
        self.get_value(Self::info_badge_corner_radius_property())
    }

    /// Sets the corner radius of the badge.
    pub fn set_info_badge_corner_radius(&self, value: CornerRadius) {
        self.set_value(Self::info_badge_corner_radius_property(), value);
    }

    /// Gets the icon element of the icon source of the badge.
    pub fn icon_element(&self) -> Option<Ref<IconElement>> {
        self.get_value(Self::icon_element_property())
    }

    /// Sets the icon element of the icon source of the badge.
    pub fn set_icon_element(&self, value: Option<Ref<IconElement>>) {
        self.set_value(Self::icon_element_property(), value);
    }
}
