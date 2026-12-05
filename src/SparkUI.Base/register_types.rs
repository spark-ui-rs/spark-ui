//! The type table of this crate: its namespaces and its classes.
//!
//! Types become known by name when they are initialised on a thread; this
//! list makes the ones that were never used known too (markup can name any
//! of them). Registration is explicit: an application (or the markup
//! loader) calls the `register_types()` of each crate it uses. There is no
//! life-before-main registration.
//!
//! Keep the list complete: every `spark_class!`, `spark_static_type!` and
//! `impl StaticType` of the crate has an entry (a test checks it against the
//! sources), under the namespace of the upstream type.

use crate::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use crate::{StaticType, TypeInfo};

/// The dotted namespaces of the modules of this crate. A type belongs to the
/// namespace of the longest module path that is a prefix of the path of its
/// declaring module, so a file that differs from its directory gets an entry
/// of its own.
const NAMESPACES: &[(&str, &str)] = &[
    ("spark_ui_base", "SparkUI"),
    ("spark_ui_base::combined_geometry", "SparkUI.Media"),
    ("spark_ui_base::rotate_3d_transform", "SparkUI.Media"),
    ("spark_ui_base::animation", "SparkUI.Animation"),
    (
        "spark_ui_base::animation::easings",
        "SparkUI.Animation.Easings",
    ),
    ("spark_ui_base::collections", "SparkUI.Collections"),
    ("spark_ui_base::controls", "SparkUI.Controls"),
    ("spark_ui_base::data", "SparkUI.Data"),
    ("spark_ui_base::input", "SparkUI.Input"),
    (
        "spark_ui_base::input::gesture_recognizers",
        "SparkUI.Input.GestureRecognizers",
    ),
    (
        "spark_ui_base::input::text_input",
        "SparkUI.Input.TextInput",
    ),
    ("spark_ui_base::interactivity", "SparkUI.Interactivity"),
    ("spark_ui_base::layout", "SparkUI.Layout"),
    ("spark_ui_base::logical_tree", "SparkUI.LogicalTree"),
    ("spark_ui_base::media", "SparkUI.Media"),
    ("spark_ui_base::media::imaging", "SparkUI.Media.Imaging"),
    ("spark_ui_base::media::immutable", "SparkUI.Media.Immutable"),
    (
        "spark_ui_base::media::transformation",
        "SparkUI.Media.Transformation",
    ),
    ("spark_ui_base::platform", "SparkUI.Platform"),
    ("spark_ui_base::rendering", "SparkUI.Rendering"),
    ("spark_ui_base::styling", "SparkUI.Styling"),
    ("spark_ui_base::threading", "SparkUI.Threading"),
    ("spark_ui_base::visual_tree", "SparkUI.VisualTree"),
];

/// What this crate states about itself for markup: its assembly name and
/// the namespaces the XML namespace of the framework maps to.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Base",
    crate_name: "spark_ui_base",
    xmlns_definitions: &[
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Animation",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Animation.Easings",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Data",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Data.Converters",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Input",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Input.GestureRecognizers",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Input.TextInput",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Layout",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.LogicalTree",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Media",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Media.Imaging",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Media.Transformation",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Styling",
        },
    ],
    xmlns_prefixes: &[],
    metadata: &[],
};

macro_rules! types {
    ($($type_:ty),* $(,)?) => {
        &[$(<$type_ as StaticType>::TYPE),*]
    };
}

/// Registers the namespaces and the types of this crate with the table of
/// known types ([`TypeInfo::find`]). Cheap and idempotent; nothing is
/// initialised until a type is used or looked into.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        MarkupAssembly::register_table(&ASSEMBLY);
        crate::markup_types::register();
    });
}

/// The types [`register_types`] registers. For tests only: the snapshot of the property defaults
/// of `spark-ui-controls` walks them (a type a test registers by using it is not among them).
#[cfg(feature = "testing")]
#[doc(hidden)]
pub fn registered_type_list() -> &'static [&'static TypeInfo] {
    TYPES
}

const TYPES: &[&TypeInfo] = types![
    // spark-ui
    crate::SparkObject,
    crate::StyledElement,
    crate::Visual,
    // SparkUI.Animation
    crate::animation::Animatable,
    crate::animation::Animation,
    crate::animation::AnimatorKeyFrame,
    crate::animation::KeyFrame,
    crate::animation::KeySpline,
    crate::animation::TransitionBase,
    crate::animation::BoolTransition,
    crate::animation::BoxShadowsTransition,
    crate::animation::BrushTransition,
    crate::animation::ColorTransition,
    crate::animation::CornerRadiusTransition,
    crate::animation::DoubleTransition,
    crate::animation::EffectTransition,
    crate::animation::FloatTransition,
    crate::animation::IntegerTransition,
    crate::animation::PointTransition,
    crate::animation::RelativePointTransition,
    crate::animation::SizeTransition,
    crate::animation::SolidColorBrushTransition,
    crate::animation::ThicknessTransition,
    crate::animation::TransformOperationsTransition,
    crate::animation::VectorTransition,
    // SparkUI.Controls
    crate::controls::NameScope,
    crate::controls::ResourceDictionary,
    crate::controls::ResourceProvider,
    // SparkUI.Input
    crate::input::AccessKeyHandler,
    crate::input::DragDrop,
    crate::input::FocusManager,
    crate::input::Gestures,
    crate::input::InputElement,
    crate::input::InputMethod,
    crate::input::InputScope,
    crate::input::InputScopeName,
    crate::input::KeyBinding,
    crate::input::KeyboardNavigation,
    crate::input::navigation::XYFocus,
    // SparkUI.Input.GestureRecognizers
    crate::input::gesture_recognizers::GestureRecognizer,
    crate::input::gesture_recognizers::PinchGestureRecognizer,
    crate::input::gesture_recognizers::PullGestureRecognizer,
    crate::input::gesture_recognizers::ScrollGestureRecognizer,
    crate::input::gesture_recognizers::SwipeGestureRecognizer,
    // SparkUI.Input.TextInput
    crate::input::text_input::TextInputOptions,
    // SparkUI.Interactivity
    crate::interactivity::Interactive,
    // SparkUI.Layout
    crate::layout::Layoutable,
    // SparkUI.Media
    crate::media::AcrylicBrush,
    crate::media::ArcSegment,
    crate::media::BezierSegment,
    crate::media::BitmapCache,
    crate::media::Brush,
    crate::media::CacheMode,
    crate::media::CombinedGeometry,
    crate::media::ConicGradientBrush,
    crate::media::DashStyle,
    crate::media::Drawing,
    crate::media::DrawingBrush,
    crate::media::DrawingGroup,
    crate::media::DrawingImage,
    crate::media::EllipseGeometry,
    crate::media::ExperimentalAcrylicMaterial,
    crate::media::Geometry,
    crate::media::GeometryDrawing,
    crate::media::GeometryGroup,
    crate::media::GlyphRunDrawing,
    crate::media::GradientBrush,
    crate::media::GradientStop,
    crate::media::ImageBrush,
    crate::media::ImageDrawing,
    crate::media::ImmutableGeometry,
    crate::media::LineGeometry,
    crate::media::LineSegment,
    crate::media::LinearGradientBrush,
    crate::media::MatrixTransform,
    crate::media::PathFigure,
    crate::media::PathGeometry,
    crate::media::PathSegment,
    crate::media::Pen,
    crate::media::PlatformGeometry,
    crate::media::PolyBezierSegment,
    crate::media::PolyLineSegment,
    crate::media::PolylineGeometry,
    crate::media::QuadraticBezierSegment,
    crate::media::RadialGradientBrush,
    crate::media::RectangleGeometry,
    crate::media::Rotate3DTransform,
    crate::media::RotateTransform,
    crate::media::ScaleTransform,
    crate::media::Shadow,
    crate::media::SkewTransform,
    crate::media::SolidColorBrush,
    crate::media::StreamGeometry,
    crate::media::TextDecoration,
    crate::media::ThemeShadow,
    crate::media::TileBrush,
    crate::media::Transform,
    crate::media::TransformGroup,
    crate::media::TranslateTransform,
    crate::media::VisualBrush,
    crate::media::XamlCompositionBrushBase,
    crate::media::XamlLight,
    crate::media::effects::BlurEffect,
    crate::media::effects::DropShadowDirectionEffect,
    crate::media::effects::DropShadowEffect,
    crate::media::effects::DropShadowEffectBase,
    crate::media::effects::Effect,
    crate::media::effects::library::InteractiveBurningFlameEffect,
    crate::media::effects::library::InteractivePointerSpotlightEffect,
    crate::media::effects::library::InteractiveReactiveGridEffect,
    crate::media::effects::library::InteractiveWaterRippleEffect,
    // SparkUI.Media.Imaging
    crate::media::imaging::CroppedBitmap,
    // SparkUI.Styling
    crate::styling::Container,
    crate::styling::ContainerQuery,
    crate::styling::ControlTheme,
    crate::styling::Style,
    crate::styling::StyleBase,
    crate::styling::Styles,
];
