//! The type table of this crate: its namespaces, its classes, what it
//! states about itself for markup, its embedded documents and the loader
//! of the documents with a class.

use crate::accents::{SystemAccentColors, SystemColors};
use crate::converters::{CornerRadiusToThicknessConverter, CornerRadiusToThicknessConverterKind};
use crate::primitives::{InfoBarPanel, TabViewEqualWidthPanel};
use crate::winui_theme::{DensityStyle, WinUITheme};
use spark_ui_base::data::converters::IValueConverter;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::metadata::{
    MarkupAssembly, MarkupType, MarkupTyped, XmlnsDefinition, SPARK_XML_NAMESPACE,
};
use spark_ui_base::TypeInfo;
use spark_ui_markup_xaml::SparkXamlLoader;
use std::rc::Rc;

/// The dotted namespaces of the modules of this crate.
const NAMESPACES: &[(&str, &str)] = &[
    ("spark_ui_themes_winui", "SparkUI.Themes.WinUI"),
    (
        "spark_ui_themes_winui::accents",
        "SparkUI.Themes.WinUI.Accents",
    ),
    (
        "spark_ui_themes_winui::converters",
        "SparkUI.Themes.WinUI.Converters",
    ),
    (
        "spark_ui_themes_winui::primitives",
        "SparkUI.Themes.WinUI.Primitives",
    ),
];

/// What this crate states about itself for markup: its assembly name and
/// the namespace the XML namespace of the framework maps to.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Themes.WinUI",
    crate_name: "spark_ui_themes_winui",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkUI.Themes.WinUI",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};

const TYPES: &[&TypeInfo] = &[
    WinUITheme::TYPE,
    SystemAccentColors::TYPE,
    SystemColors::TYPE,
    InfoBarPanel::TYPE,
    TabViewEqualWidthPanel::TYPE,
];

const MARKUP_TYPES: &[&MarkupType] = &[
    <DensityStyle as MarkupTyped>::MARKUP,
    <CornerRadiusToThicknessConverter as MarkupTyped>::MARKUP,
    <CornerRadiusToThicknessConverterKind as MarkupTyped>::MARKUP,
];

/// Registers the namespaces, the types, the assembly, the embedded
/// documents and the document loader of this crate (and of the crates it is
/// built on). Cheap and idempotent.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_markup_xaml::register_types();
        spark_ui_dialogs::register_types();
        spark_ui_media_camera_controls::register_types();
        spark_ui_media_video_controls::register_types();
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        MarkupType::register_table(MARKUP_TYPES);
        ValueTypes::register_global(register_value_types);
        MarkupAssembly::register_table(&ASSEMBLY);
        crate::assets::register();
        SparkXamlLoader::register_compiled_xaml(ASSEMBLY.name, crate::compiled_xaml::try_load);
    });
}

/// What the untyped value conversions must know about the types of this crate: the nullable
/// forms of the enumerations and of the converter, and the converter as its contract.
fn register_value_types() {
    ValueTypes::register_nullable::<DensityStyle>();
    ValueTypes::register_nullable::<CornerRadiusToThicknessConverterKind>();
    ValueTypes::register_nullable::<Rc<CornerRadiusToThicknessConverter>>();
    ValueTypes::register_cast::<Rc<CornerRadiusToThicknessConverter>, Rc<dyn IValueConverter>>(
        |c| c.clone(),
    );
}
