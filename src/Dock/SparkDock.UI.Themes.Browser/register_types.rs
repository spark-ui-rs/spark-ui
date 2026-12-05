//! Theme assembly and compiled markup registration.
use crate::BrowserTabTheme;
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::TypeInfo;
const NAMESPACES: &[(&str, &str)] = &[(
    "sparkdock_ui_themes_browser::browser_tab_theme",
    "SparkDock.UI.Themes.Browser",
)];
/// Source theme assembly identity and default framework XML namespace.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.UI.Themes.Browser",
    crate_name: "sparkdock_ui_themes_browser",
    xmlns_definitions: &[
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkDock.UI.Themes.Browser",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Markup.Xaml.MarkupExtensions",
        },
    ],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[crate::BrowserTabTheme],types:[crate::OnPlatformThicknessMetadata,crate::OnPlatformDoubleMetadata],contracts:[],generics:[],generic_contracts:[]}
/// Registers native docking types, this theme and its compiled resources.
pub fn register_types() {
    spark_ui_markup_xaml::register_types();
    sparkdock_ui::register_types();
    sparkdock_ui_themes_fluent::register_types();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[BrowserTabTheme::TYPE]);
    register_rust_paths();
    use spark_ui_base::{
        data::core::ValueTypes,
        metadata::{MarkupType, MarkupTyped},
    };
    type NativePlatform =
        spark_ui_markup_xaml::markup_extensions::OnPlatformExtensionOf<spark_ui_base::Thickness>;
    ValueTypes::register_reference::<NativePlatform>();
    MarkupType::register_table(&[
        crate::OnPlatformThicknessMetadata::MARKUP,
        crate::OnPlatformDoubleMetadata::MARKUP,
    ]);
    ValueTypes::register_reference::<
        spark_ui_markup_xaml::markup_extensions::OnPlatformExtensionOf<f64>,
    >();
    spark_ui_base::__spark_compiler_metadata! {
        spark_ui_base::metadata::register_type_rust_paths(&[(||std::any::TypeId::of::<std::rc::Rc<NativePlatform>>(),"::std::rc::Rc<::spark_ui_markup_xaml::markup_extensions::OnPlatformExtensionOf<::spark_ui_base::Thickness>>"),(||std::any::TypeId::of::<std::rc::Rc<spark_ui_markup_xaml::markup_extensions::OnPlatformExtensionOf<f64>>>(),"::std::rc::Rc<::spark_ui_markup_xaml::markup_extensions::OnPlatformExtensionOf<f64>>")]);
    }

    MarkupAssembly::register_table(&ASSEMBLY);
    crate::compiled_markup::register();
}
