//! The type table of this crate: its namespaces, its classes, what it
//! states about itself for markup, its embedded assets and its compiled
//! markup.

use crate::internal::{
    ChildFitter, FileSizeStringConverter, ManagedFileChooserFilterViewModel,
    ManagedFileChooserItemType, ManagedFileChooserItemViewModel, ManagedFileChooserViewModel,
    ResourceSelectorConverter,
};
use crate::{ManagedFileChooser, ManagedFileChooserOverwritePrompt};
use spark_ui_base::data::converters::IValueConverter;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::metadata::{MarkupAssembly, MarkupType, MarkupTyped};
use spark_ui_base::TypeInfo;
use spark_ui_controls::primitives::SelectedItemsList;
use std::rc::Rc;

/// The dotted namespaces of the modules of this crate.
const NAMESPACES: &[(&str, &str)] = &[
    ("spark_ui_dialogs", "SparkUI.Dialogs"),
    ("spark_ui_dialogs::internal", "SparkUI.Dialogs.Internal"),
];

/// What this crate states about itself for markup: its assembly name. The
/// upstream project maps no XML namespace; its documents name it with
/// `using:`.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Dialogs",
    crate_name: "spark_ui_dialogs",
    xmlns_definitions: &[],
    xmlns_prefixes: &[],
    metadata: &[],
};

const TYPES: &[&TypeInfo] = &[
    ManagedFileChooser::TYPE,
    ManagedFileChooserOverwritePrompt::TYPE,
    // SparkUI.Dialogs.Internal
    ChildFitter::TYPE,
    ResourceSelectorConverter::TYPE,
];

const MARKUP_TYPES: &[&MarkupType] = &[
    <FileSizeStringConverter as MarkupTyped>::MARKUP,
    <ManagedFileChooserFilterViewModel as MarkupTyped>::MARKUP,
    <ManagedFileChooserItemType as MarkupTyped>::MARKUP,
    <ManagedFileChooserItemViewModel as MarkupTyped>::MARKUP,
    <ManagedFileChooserViewModel as MarkupTyped>::MARKUP,
];

// The lists of the view models that are delivered to items source properties.
spark_ui_controls::spark_markup_list!(ItemViewModelList: Rc<ManagedFileChooserItemViewModel>);
spark_ui_controls::spark_markup_list!(FilterViewModelList: Rc<ManagedFileChooserFilterViewModel>);

/// Registers the namespaces, the types, the assembly, the embedded assets
/// and the compiled markup of this crate (and of the crates it is built
/// on). Cheap and idempotent.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_markup_xaml::register_types();
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        MarkupType::register_table(MARKUP_TYPES);
        ItemViewModelList::register();
        FilterViewModelList::register();
        ValueTypes::register_global(register_value_types);
        MarkupAssembly::register_table(&ASSEMBLY);
        // The assets (`Assets/`) and the loader table of the compiled markup, which the build
        // of the crate generates: up front only with the tables of types, where a document is
        // loaded by a URI nothing in the code names (the run-time loader, the designer, hot reload).
        if ValueTypes::TYPE_TABLES {
            register_compiled_markup();
        }
    });
}

/// Registers the assets and the loader table of the compiled markup of this crate. Cheap and
/// idempotent.
pub(crate) fn register_compiled_markup() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(crate::compiled_markup::register);
}

/// What the untyped value conversions must know about the types of this
/// crate: the view models and converters are reference types, the
/// converter is assignable to its contract.
fn register_value_types() {
    ValueTypes::register_reference::<FileSizeStringConverter>();
    ValueTypes::register_reference::<ManagedFileChooserFilterViewModel>();
    ValueTypes::register_reference::<ManagedFileChooserItemViewModel>();
    ValueTypes::register_reference::<ManagedFileChooserViewModel>();
    ValueTypes::register_cast::<Rc<FileSizeStringConverter>, Rc<dyn IValueConverter>>(|c| {
        c.clone()
    });
    ValueTypes::register_display::<ManagedFileChooserFilterViewModel>();
    ValueTypes::register_nullable::<ManagedFileChooserItemType>();
    ValueTypes::register_nullable::<SelectedItemsList>();
}
