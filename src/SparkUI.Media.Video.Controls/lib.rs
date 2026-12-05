//! Video-specific UI, layered on the common media texture presenter.
#![forbid(unsafe_code)]
pub mod automation;
pub use spark_ui_media_controls::{TextureFrameImporter, TexturePresenter};
mod full_window;
mod media_player_element;
mod media_player_presenter;
mod media_transport_controls;
pub use media_player_element::*;
pub use media_player_presenter::*;
pub use media_transport_controls::*;
// Shared by runtime registration and the build-time XAML metadata scanner.
const NAMESPACES: &[(&str, &str)] = &[(
    "spark_ui_media_video_controls",
    "SparkUI.Media.Video.Controls",
)];
pub static ASSEMBLY: spark_ui_base::metadata::MarkupAssembly =
    spark_ui_base::metadata::MarkupAssembly {
        name: "SparkUI.Media.Video.Controls",
        crate_name: "spark_ui_media_video_controls",
        xmlns_definitions: &[spark_ui_base::metadata::XmlnsDefinition {
            xml_namespace: spark_ui_base::metadata::SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Media.Video.Controls",
        }],
        xmlns_prefixes: &[],
        metadata: &[],
    };
spark_ui_base::spark_rust_paths! {
    classes: [crate::MediaPlayerElement, crate::MediaPlayerPresenter, crate::MediaTransportControls],
    types: [crate::FastPlayFallbackBehaviour], contracts: [], generics: [], generic_contracts: [],
}
const TYPES: &[&spark_ui_base::TypeInfo] = &[
    MediaPlayerElement::TYPE,
    automation::MediaPlayerElementAutomationPeer::TYPE,
    MediaPlayerPresenter::TYPE,
    MediaTransportControls::TYPE,
    automation::MediaTransportControlsAutomationPeer::TYPE,
];
/// Registers the namespaces, the assembly and the table of types of this crate (and of the
/// crates it is built on). Cheap and idempotent. The themes of the WinUI family call it, so the
/// table is trimmed as that of every crate of the framework (`TypeInfo::register_table`): an
/// application that shows no media control links none.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_media_controls::register_types();
        spark_ui_base::TypeInfo::register_namespaces(NAMESPACES);
        spark_ui_base::metadata::MarkupAssembly::register_table(&ASSEMBLY);
        register_rust_paths();
        spark_ui_base::TypeInfo::register_table(TYPES);
    });
}

/// Optional media controls whose control themes belong to the WinUI family.
pub const WINUI_ONLY_CONTROLS: &[(&spark_ui_base::TypeInfo, &str)] = &[
    (
        MediaPlayerElement::TYPE,
        "Portable media UI styled by the WinUI theme and its derived themes",
    ),
    (
        MediaPlayerPresenter::TYPE,
        "Portable media UI styled by the WinUI theme and its derived themes",
    ),
    (
        MediaTransportControls::TYPE,
        "Portable media UI styled by the WinUI theme and its derived themes",
    ),
];
