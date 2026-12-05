//! The diagnostic of the framework language over the real registries: what
//! the compiler looks up by name must be resolvable before any document can
//! be loaded at run time.

use std::rc::Rc;

use spark_ui_markup_xaml_loader::compiler_extensions::transformers::SparkXamlIlWellKnownTypes;
use spark_ui_markup_xaml_loader::compiler_extensions::SparkXamlIlLanguage;
use spark_ui_markup_xaml_loader::SparkXamlIlRuntimeCompiler;
use xamlx::type_system::IXamlTypeSystem;

/// The types the language and the well-known types of the compiler look up
/// by name.
const WELL_KNOWN_TYPE_NAMES: &[&str] = &[
    "SparkUI.Animation.Transitions",
    "SparkUI.AttachedProperty`1",
    "SparkUI.Collections.SparkListConverter`1",
    "SparkUI.Collections.SparkList`1",
    "SparkUI.Controls.Classes",
    "SparkUI.Controls.ColumnDefinition",
    "SparkUI.Controls.ColumnDefinitions",
    "SparkUI.Controls.ContentControl",
    "SparkUI.Controls.Control",
    "SparkUI.Controls.GridLength",
    "SparkUI.Controls.GridUnitType",
    "SparkUI.Controls.IDeferredContent",
    "SparkUI.Controls.INameScope",
    "SparkUI.Controls.IResourceDictionary",
    "SparkUI.Controls.ITemplate`1",
    "SparkUI.Controls.IThemeVariantProvider",
    "SparkUI.Controls.ItemsControl",
    "SparkUI.Controls.NameScope",
    "SparkUI.Controls.ResourceDictionary",
    "SparkUI.Controls.RowDefinition",
    "SparkUI.Controls.RowDefinitions",
    "SparkUI.Controls.Templates.IDataTemplate",
    "SparkUI.Controls.WindowIcon",
    "SparkUI.Controls.WindowTransparencyLevel",
    "SparkUI.CornerRadius",
    "SparkUI.Data.AssignBindingAttribute",
    "SparkUI.Data.BindingBase",
    "SparkUI.Data.BindingExpressionBase",
    "SparkUI.Data.BindingPriority",
    "SparkUI.Data.CompiledBinding",
    "SparkUI.Data.CompiledBindingPath",
    "SparkUI.Data.CompiledBindingPathBuilder",
    "SparkUI.Data.Core.ClrPropertyInfo",
    "SparkUI.Data.Core.ClrPropertyInfo`2",
    "SparkUI.Data.Core.IPropertyInfo",
    "SparkUI.Data.Core.IPropertyInfo`2",
    "SparkUI.Data.Core.Plugins.IPropertyAccessor",
    "SparkUI.Data.MultiBinding",
    "SparkUI.Data.RelativeSource",
    "SparkUI.SparkObject",
    "SparkUI.SparkObjectExtensions",
    "SparkUI.SparkProperty",
    "SparkUI.SparkProperty`1",
    "SparkUI.Input.Cursor",
    "SparkUI.Input.StandardCursorType",
    "SparkUI.Interactivity.Interactive",
    "SparkUI.Interactivity.RoutedEvent",
    "SparkUI.Interactivity.RoutedEventArgs",
    "SparkUI.Markup.Xaml.Converters.BitmapTypeConverter",
    "SparkUI.Markup.Xaml.Converters.SparkUriTypeConverter",
    "SparkUI.Markup.Xaml.Converters.FontFamilyTypeConverter",
    "SparkUI.Markup.Xaml.Converters.IconTypeConverter",
    "SparkUI.Markup.Xaml.Converters.PointsListTypeConverter",
    "SparkUI.Markup.Xaml.Converters.TimeSpanTypeConverter",
    "SparkUI.Markup.Xaml.Diagnostics.XamlSourceInfo",
    "SparkUI.Markup.Xaml.IProvideValueTarget",
    "SparkUI.Markup.Xaml.IRootObjectProvider",
    "SparkUI.Markup.Xaml.IUriContext",
    "SparkUI.Markup.Xaml.MarkupExtensions.CompiledBindingExtension",
    "SparkUI.Markup.Xaml.MarkupExtensions.CompiledBindings.PropertyInfoAccessorFactory",
    "SparkUI.Markup.Xaml.MarkupExtensions.On",
    "SparkUI.Markup.Xaml.MarkupExtensions.ReflectionBindingExtension",
    "SparkUI.Markup.Xaml.MarkupExtensions.ResolveByNameExtension",
    "SparkUI.Markup.Xaml.Styling.MergeResourceInclude",
    "SparkUI.Markup.Xaml.Styling.ResourceInclude",
    "SparkUI.Markup.Xaml.Styling.StyleInclude",
    "SparkUI.Markup.Xaml.Templates.ControlTemplate",
    "SparkUI.Markup.Xaml.Templates.DataTemplate",
    "SparkUI.Markup.Xaml.XamlIl.Runtime.ISparkXamlIlEagerParentStackProvider",
    "SparkUI.Markup.Xaml.XamlIl.Runtime.ISparkXamlIlParentStackProvider",
    "SparkUI.Markup.Xaml.XamlIl.Runtime.ISparkXamlIlXmlNamespaceInfoProvider",
    "SparkUI.Markup.Xaml.XamlIl.Runtime.XamlIlRuntimeHelpers",
    "SparkUI.Matrix",
    "SparkUI.Media.Color",
    "SparkUI.Media.FontFamily",
    "SparkUI.Media.IBrush",
    "SparkUI.Media.IImage",
    "SparkUI.Media.IImageBrushSource",
    "SparkUI.Media.Imaging.Bitmap",
    "SparkUI.Media.Immutable.ImmutableSolidColorBrush",
    "SparkUI.Media.TextDecorationCollection",
    "SparkUI.Media.TextDecorations",
    "SparkUI.Media.TextTrimming",
    "SparkUI.Metadata.ContentAttribute",
    "SparkUI.Metadata.ControlTemplateScopeAttribute",
    "SparkUI.Metadata.DataTypeAttribute",
    "SparkUI.Metadata.DependsOnAttribute",
    "SparkUI.Metadata.SparkListAttribute",
    "SparkUI.Metadata.IAddChild",
    "SparkUI.Metadata.IAddChild`1",
    "SparkUI.Metadata.InheritDataTypeFromAttribute",
    "SparkUI.Metadata.InheritDataTypeFromItemsAttribute",
    "SparkUI.Metadata.MarkupExtensionDefaultOptionAttribute",
    "SparkUI.Metadata.MarkupExtensionOptionAttribute",
    "SparkUI.Metadata.TemplateContentAttribute",
    "SparkUI.Metadata.TrimSurroundingWhitespaceAttribute",
    "SparkUI.Metadata.UsableDuringInitializationAttribute",
    "SparkUI.Metadata.WhitespaceSignificantCollectionAttribute",
    "SparkUI.Metadata.XmlnsDefinitionAttribute",
    "SparkUI.Point",
    "SparkUI.RelativePoint",
    "SparkUI.RelativeUnit",
    "SparkUI.Size",
    "SparkUI.StyledElement",
    "SparkUI.StyledElementExtensions",
    "SparkUI.StyledProperty`1",
    "SparkUI.Styling.ContainerQuery",
    "SparkUI.Styling.ControlTheme",
    "SparkUI.Styling.IStyle",
    "SparkUI.Styling.Selectors",
    "SparkUI.Styling.Setter",
    "SparkUI.Styling.SetterBase",
    "SparkUI.Styling.Style",
    "SparkUI.Styling.StyleQueries",
    "SparkUI.Styling.Styles",
    "SparkUI.Styling.ThemeVariant",
    "SparkUI.Thickness",
    "SparkUI.UnsetValueType",
    "SparkUI.Utilities.TypeUtilities",
    "SparkUI.Vector",
    "System.Collections.Generic.IDictionary`2",
    "System.Collections.Generic.IReadOnlyList`1",
    "System.ComponentModel.CultureInfoConverter",
    "System.ComponentModel.ISupportInitialize",
    "System.EventHandler`1",
    "System.Globalization.CultureInfo",
    "System.IDisposable",
    "System.IObservable`1",
    "System.Int32",
    "System.Int64",
    "System.Threading.Tasks.Task`1",
    "System.TimeSpan",
    "System.UInt32",
    "System.Uri",
    "System.UriKind",
    "System.WeakReference`1",
    "System.Windows.Input.ICommand",
];

/// Reports what the language still cannot resolve over the real registries:
/// every missing type name at once, then the first member the well-known
/// types fail on. Fails while anything is missing.
#[test]
fn the_framework_language_resolves_over_the_registered_metadata() {
    crate::register_types();
    let system = SparkXamlIlRuntimeCompiler::type_system();
    let type_system: Rc<dyn IXamlTypeSystem> = system.as_type_system();
    let missing: Vec<&str> = WELL_KNOWN_TYPE_NAMES
        .iter()
        .copied()
        .filter(|name| type_system.find_type(name).is_none())
        .collect();
    let language = SparkXamlIlLanguage::configure(&type_system)
        .err()
        .map(|e| e.message());
    let well_known = SparkXamlIlWellKnownTypes::new(&type_system)
        .err()
        .map(|e| e.message());
    assert!(
        missing.is_empty() && language.is_none() && well_known.is_none(),
        "unresolved types: {missing:#?}
language: {language:?}
well-known types: {well_known:?}"
    );
}
