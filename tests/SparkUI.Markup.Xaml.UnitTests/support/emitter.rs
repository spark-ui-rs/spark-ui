//! Not a port of an upstream file: the classes the corpus of the differential
//! harness of the Rust emitter (`crate::emitter`) needs beyond the framework.
//! Generated code names them by the public Rust paths registered here.

use std::rc::{Rc, Weak};

use spark_ui_base::collections::SparkList;
use spark_ui_base::data::core::{ValueType, ValueTypes};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::metadata::{IServiceProvider, MarkupType, MarkupTyped};
use spark_ui_base::styling::DuplicateSetterError;
use spark_ui_base::utilities::{CultureInfo, UriRef};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_markup_type,
    spark_properties, BoxedValue, InitializationError, Ref, SparkObjectImpl, SparkProperty,
    StyledElementImpl, StyledElementImplExt, StyledProperty, TypeInfo, VisualImpl,
};
use spark_ui_controls::{Control, ControlImpl};
use spark_ui_markup_xaml::converters::{ITypeDescriptorContext, TypeConverter};
use spark_ui_markup_xaml::{ServiceProviderExtensions, XamlLoadError};

use super::xaml::event_tests::{MyButton, MyHost, MyPanel};
use super::TypeModule;

/// A control whose `EndInit` fails, after ending the initialisation, with the
/// error a style with two setters for its `Tag` gives: the failure of a member
/// generated code calls.
#[repr(C)]
pub struct FailingEndInit {
    base: Control,
}

spark_class!(FailingEndInit: Control);
spark_impl_classes!(FailingEndInit: VisualImpl, LayoutableImpl, InteractiveImpl, InputElementImpl, ControlImpl);
spark_class_info!(FailingEndInit {
    new: FailingEndInit::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests" },
});

impl SparkObjectImpl for FailingEndInit {}

impl StyledElementImpl for FailingEndInit {
    fn try_end_init(this: &Self) -> Result<(), InitializationError> {
        Self::parent_try_end_init(this)?;
        Err(InitializationError::DuplicateSetter(DuplicateSetterError {
            property: "Tag".to_string(),
            style: "FailingEndInit".to_string(),
        }))
    }
}

impl FailingEndInit {
    pub fn construct() -> Self {
        Self {
            base: Control::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}

// --- The type converter of the corpus ---------------------------------------

/// What the type converter of the corpus converts a text to.
pub struct Caption {
    text: String,
}

crate::test_identity_eq!(Caption);

impl Caption {
    pub fn new(text: &str) -> Rc<Self> {
        Rc::new(Self {
            text: text.to_string(),
        })
    }

    pub fn text(&self) -> String {
        self.text.clone()
    }
}

spark_markup_type!(class Caption {
    this: Rc<Caption>,
    handles: [Rc<Caption>, Option<Rc<Caption>>],
    namespace: "SparkUI.Markup.Xaml.UnitTests",
    properties: [
        Text: String { get: |this: &Rc<Caption>| this.text() },
    ],
});

/// Converts a text to a caption when the document is loaded, with what the context it is
/// given states: `/name` is the name after the base URI of the document, `@name` the name
/// after the class of the nearest parent that is a control. `none` is no caption (null),
/// `number` a value that is no caption, and a text that starts with `!` is not converted.
pub struct CaptionConverter {
    this: Weak<CaptionConverter>,
}

crate::test_identity_eq!(CaptionConverter);

impl CaptionConverter {
    pub fn new() -> Rc<Self> {
        Rc::new_cyclic(|this| Self { this: this.clone() })
    }

    fn as_type_converter(&self) -> Rc<dyn TypeConverter> {
        self.this
            .upgrade()
            .expect("the converter is alive while it is used")
    }
}

impl TypeConverter for CaptionConverter {
    fn can_convert_from(
        &self,
        _context: Option<&Rc<dyn ITypeDescriptorContext>>,
        source_type: ValueType,
    ) -> bool {
        source_type.is_string()
    }

    fn convert_from(
        &self,
        context: Option<&Rc<dyn ITypeDescriptorContext>>,
        _culture: Option<&CultureInfo>,
        value: Option<&BoxedValue>,
    ) -> Result<Option<BoxedValue>, XamlLoadError> {
        let text = value
            .and_then(|value| value.downcast_ref::<String>())
            .ok_or_else(|| XamlLoadError::with_message("CaptionConverter converts a text."))?;
        let service_provider = context.map(|context| {
            let service_provider: Rc<dyn IServiceProvider> = context.clone();
            service_provider
        });
        let caption = match text.as_str() {
            "none" => return Ok(None),
            "number" => return Ok(Some(Rc::new(1i32))),
            failing if failing.starts_with('!') => {
                return Err(XamlLoadError::with_message(format!(
                    "No caption is made of '{failing}'."
                )))
            }
            rooted if rooted.starts_with('/') => {
                let base_uri = service_provider
                    .as_ref()
                    .and_then(|service_provider| service_provider.get_context_base_uri());
                format!(
                    "{}{rooted}",
                    base_uri.map_or("(no base URI)".to_string(), |uri| uri.to_string())
                )
            }
            relative if relative.starts_with('@') => {
                let parent = service_provider.as_ref().and_then(|service_provider| {
                    service_provider.get_first_parent::<Ref<Control>>()
                });
                format!(
                    "{}{relative}",
                    parent.map_or("(no parent)".to_string(), |parent| parent
                        .get_type()
                        .name()
                        .to_string())
                )
            }
            plain => plain.to_string(),
        };
        Ok(Some(Rc::new(Caption::new(&caption))))
    }
}

spark_markup_type!(class CaptionConverter {
    this: Rc<CaptionConverter>,
    handles: [CaptionConverter, Rc<CaptionConverter>, Option<Rc<CaptionConverter>>],
    namespace: "SparkUI.Markup.Xaml.UnitTests",
    base: Rc<dyn TypeConverter>,
    constructors: [() => CaptionConverter::new],
    methods: [
        fn CanConvertFrom(Option<Rc<dyn ITypeDescriptorContext>>, ValueType) -> bool =>
            |this: &Rc<CaptionConverter>, context: Option<Rc<dyn ITypeDescriptorContext>>, source_type: ValueType| {
                this.can_convert_from(context.as_ref(), source_type)
            },
        try fn ConvertFrom(Option<Rc<dyn ITypeDescriptorContext>>, Option<CultureInfo>, Option<BoxedValue>) -> Option<BoxedValue> =>
            |this: &Rc<CaptionConverter>,
             context: Option<Rc<dyn ITypeDescriptorContext>>,
             culture: Option<CultureInfo>,
             value: Option<BoxedValue>| {
                this.convert_from(context.as_ref(), culture.as_ref(), value.as_ref())
            },
    ],
});

/// A control whose registered property states its type converter with an attribute on
/// the property: a text assigned to it in markup is converted when the document is loaded.
#[repr(C)]
pub struct Captioned {
    base: Control,
}

spark_class!(Captioned: Control);
spark_impl_classes!(Captioned: SparkObjectImpl, StyledElementImpl, VisualImpl, LayoutableImpl, InteractiveImpl, InputElementImpl, ControlImpl);
spark_class_info!(Captioned {
    new: Captioned::new,
    markup: {
        namespace: "SparkUI.Markup.Xaml.UnitTests",
        property_attributes: [Caption: [TypeConverter(type(Rc<CaptionConverter>))]],
    },
});

spark_properties! {
    impl Captioned {
        pub fn caption_property() -> StyledProperty<Option<Rc<Caption>>> {
            SparkProperty::register::<Captioned, _>("Caption", None)
        }
    }
}

impl Captioned {
    pub fn construct() -> Self {
        Self {
            base: Control::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn caption(&self) -> Option<Rc<Caption>> {
        self.get_value(Self::caption_property())
    }
}

// --- The Rust forms of a URI -------------------------------------------------

/// Not from upstream (C5 of #423, section 3.5 of docs/idiomatic-rust-signatures.md): a control
/// with a registered property of each Rust form of a URI that markup sets beside the port
/// `Uri`: a reference that can be relative (`Source`) and an absolute URL (`Address`).
#[repr(C)]
pub struct Linked {
    base: Control,
}

spark_class!(Linked: Control);
spark_impl_classes!(Linked: SparkObjectImpl, StyledElementImpl, VisualImpl, LayoutableImpl, InteractiveImpl, InputElementImpl, ControlImpl);
spark_class_info!(Linked {
    new: Linked::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests" },
});

spark_properties! {
    impl Linked {
        pub fn source_property() -> StyledProperty<Option<UriRef>> {
            SparkProperty::register::<Linked, _>("Source", None)
        }

        pub fn address_property() -> StyledProperty<Option<url::Url>> {
            SparkProperty::register::<Linked, _>("Address", None)
        }
    }
}

impl Linked {
    pub fn construct() -> Self {
        Self {
            base: Control::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn source(&self) -> Option<UriRef> {
        self.get_value(Self::source_property())
    }

    pub fn address(&self) -> Option<url::Url> {
        self.get_value(Self::address_property())
    }
}

// --- The typed list of the corpus --------------------------------------------

/// An item of the list of the corpus.
pub struct Row {
    name: String,
}

crate::test_identity_eq!(Row);

impl Row {
    pub fn new(name: &str) -> Rc<Self> {
        Rc::new(Self {
            name: name.to_string(),
        })
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }

    /// A value of a Rust type no metadata declares.
    pub fn stamp(&self) -> Stamp {
        Stamp(self.name.len() as u32)
    }

    /// A value of the nullable form of a number.
    pub fn length(&self) -> Option<i32> {
        Some(self.name.len() as i32)
    }
}

/// A Rust type no metadata declares: the type of a property a compiled binding reads,
/// which generated code cannot name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp(pub u32);

spark_markup_type!(class Row {
    this: Rc<Row>,
    handles: [Rc<Row>, Option<Rc<Row>>],
    namespace: "SparkUI.Markup.Xaml.UnitTests",
    properties: [
        Name: String { get: |this: &Rc<Row>| this.name() },
        Stamp: Stamp { get: |this: &Rc<Row>| this.stamp() },
        Length: Option<i32> { get: |this: &Rc<Row>| this.length() },
    ],
});

// The list of rows as a type of markup, declared with the macro the controls crate exports:
// the element type is what the data type of an item template is inferred from when the
// items of the control are bound to the list.
spark_ui_controls::spark_markup_list!(pub RowList: Rc<Row>);

/// The data of the document with the list: what its items control is bound to.
pub struct Table {
    rows: SparkList<Rc<Row>>,
}

crate::test_identity_eq!(Table);

impl Table {
    pub fn new() -> Rc<Self> {
        let rows = SparkList::new();
        rows.add(Row::new("first"));
        rows.add(Row::new("second"));
        Rc::new(Self { rows })
    }

    pub fn rows(&self) -> SparkList<Rc<Row>> {
        self.rows.clone()
    }
}

spark_markup_type!(class Table {
    this: Rc<Table>,
    handles: [Rc<Table>, Option<Rc<Table>>],
    namespace: "SparkUI.Markup.Xaml.UnitTests",
    constructors: [() => Table::new],
    properties: [
        Rows: SparkList<Rc<Row>> { get: |this: &Rc<Table>| this.rows() },
    ],
});

// --- A reference type in a typed list of the runtime library -----------------------

/// A shared object boxed as itself (a type registered as a reference, as a view model is):
/// its first handle is the type, the constructor of its metadata gives the `Rc`. A list of
/// the runtime library typed with it (`List<Note>`) holds the object.
pub struct Note {
    text: String,
}

crate::test_identity_eq!(Note);

impl Note {
    pub fn new(text: &str) -> Rc<Self> {
        Rc::new(Self {
            text: text.to_string(),
        })
    }

    pub fn text(&self) -> String {
        self.text.clone()
    }

    /// The words of the text, as the items source of an items control holds them: what a
    /// binding path indexes (`Words[1]`).
    pub fn words(&self) -> spark_ui_controls::ItemsSource {
        spark_ui_controls::ItemsSource::from_strs(self.text.split(' '))
    }
}

spark_markup_type!(class Note {
    this: Rc<Note>,
    handles: [Note, Rc<Note>, Option<Rc<Note>>],
    namespace: "SparkUI.Markup.Xaml.UnitTests",
    constructors: [(String) => |text: String| Note::new(&text)],
    properties: [
        Text: String { get: |this: &Rc<Note>| this.text() },
        Words: spark_ui_controls::ItemsSource { get: |this: &Rc<Note>| this.words() },
    ],
});

// --- The owner of the commands of the corpus ----------------------------------

/// The data of the document whose buttons call methods as commands: every method records
/// its call, and one has a can-execute method that depends on a property.
pub struct Desk {
    calls: std::cell::RefCell<Vec<String>>,
    armed: std::cell::Cell<bool>,
    property_changed: spark_ui_base::data::model::Event<str>,
}

crate::test_identity_eq!(Desk);

impl spark_ui_base::data::model::INotifyPropertyChanged for Desk {
    fn property_changed(&self) -> &spark_ui_base::data::model::Event<str> {
        &self.property_changed
    }
}

impl Desk {
    pub fn new() -> Rc<Self> {
        Rc::new(Self {
            calls: Default::default(),
            armed: Default::default(),
            property_changed: spark_ui_base::data::model::Event::new(),
        })
    }

    /// The calls of the methods so far, in order.
    pub fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }

    pub fn armed(&self) -> bool {
        self.armed.get()
    }

    pub fn set_armed(&self, value: bool) {
        if self.armed.replace(value) != value {
            self.property_changed.raise("Armed");
        }
    }

    pub fn save(&self) {
        self.calls.borrow_mut().push("Save".to_string());
    }

    /// A method with a parameter of a reference type, which returns a value the command drops.
    pub fn rename(&self, name: Option<String>) -> i32 {
        self.calls
            .borrow_mut()
            .push(format!("Rename {}", name.unwrap_or_default()));
        1
    }

    pub fn fire(&self, parameter: Option<BoxedValue>) {
        let parameter = parameter
            .and_then(|parameter| parameter.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        self.calls.borrow_mut().push(format!("Fire {parameter}"));
    }

    /// `[DependsOn(nameof(Armed))] bool CanFire(object parameter)`.
    pub fn can_fire(&self, _parameter: Option<BoxedValue>) -> bool {
        self.armed.get()
    }
}

spark_markup_type!(class Desk {
    this: Rc<Desk>,
    handles: [Rc<Desk>, Option<Rc<Desk>>],
    namespace: "SparkUI.Markup.Xaml.UnitTests",
    constructors: [() => Desk::new],
    properties: [
        Armed: bool { get: |this: &Rc<Desk>| this.armed(), set: |this: &Rc<Desk>, value: bool| this.set_armed(value) },
    ],
    methods: [
        fn Save() => |this: &Rc<Desk>| this.save(),
        fn Rename(Option<String>) -> i32 => |this: &Rc<Desk>, name: Option<String>| this.rename(name),
        fn Fire(Option<BoxedValue>) => |this: &Rc<Desk>, parameter: Option<BoxedValue>| this.fire(parameter),
        fn CanFire(Option<BoxedValue>) -> bool => (|this: &Rc<Desk>, parameter: Option<BoxedValue>| this.can_fire(parameter)) [DependsOn("Armed")],
    ],
    notify_property_changed: Desk,
});

pub(crate) const MODULE: TypeModule = TypeModule {
    types: &[FailingEndInit::TYPE, Captioned::TYPE, Linked::TYPE],
    markup_types: &[
        <Caption as MarkupTyped>::MARKUP,
        <CaptionConverter as MarkupTyped>::MARKUP,
        <Row as MarkupTyped>::MARKUP,
        <Table as MarkupTyped>::MARKUP,
        <Desk as MarkupTyped>::MARKUP,
        <Note as MarkupTyped>::MARKUP,
    ],
    value_types: || {
        RowList::register();
        ValueTypes::register_nullable::<Rc<Row>>();
        ValueTypes::register_nullable::<Rc<Table>>();
        ValueTypes::register_reference::<Desk>();
        ValueTypes::register_reference::<Note>();
        ValueTypes::register_nullable::<Rc<Caption>>();
        ValueTypes::register_reference::<CaptionConverter>();
        ValueTypes::register_cast::<CaptionConverter, Rc<dyn TypeConverter>>(
            CaptionConverter::as_type_converter,
        );
    },
};

/// The public Rust paths of the classes of this module, for generated code.
pub(crate) const RUST_PATHS: &[(&TypeInfo, &str)] = &[
    (
        FailingEndInit::TYPE,
        "spark_ui_markup_xaml_tests::support::emitter::FailingEndInit",
    ),
    (
        Captioned::TYPE,
        "spark_ui_markup_xaml_tests::support::emitter::Captioned",
    ),
    (
        Linked::TYPE,
        "spark_ui_markup_xaml_tests::support::emitter::Linked",
    ),
    // The classes of the class documents of the corpus.
    (
        MyButton::TYPE,
        "spark_ui_markup_xaml_tests::support::xaml::event_tests::MyButton",
    ),
    (
        MyHost::TYPE,
        "spark_ui_markup_xaml_tests::support::xaml::event_tests::MyHost",
    ),
    (
        MyPanel::TYPE,
        "spark_ui_markup_xaml_tests::support::xaml::event_tests::MyPanel",
    ),
];

/// The public Rust path of the type whose accessor of a registered property generated
/// code calls (`Captioned::caption_property()`), by the type itself.
pub(crate) const TYPE_RUST_PATHS: &[(fn() -> std::any::TypeId, &str)] = &[
    (
        || std::any::TypeId::of::<Captioned>(),
        "spark_ui_markup_xaml_tests::support::emitter::Captioned",
    ),
    (
        || std::any::TypeId::of::<Linked>(),
        "spark_ui_markup_xaml_tests::support::emitter::Linked",
    ),
];

/// The public Rust paths of the types with markup metadata of this module, for generated code.
pub(crate) const MARKUP_RUST_PATHS: &[(&MarkupType, &str, bool)] = &[
    (
        <Caption as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::Caption",
        false,
    ),
    (
        <CaptionConverter as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::CaptionConverter",
        false,
    ),
    (
        <Row as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::Row",
        false,
    ),
    (
        <RowList as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::RowList",
        false,
    ),
    (
        <Table as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::Table",
        false,
    ),
    (
        <Desk as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::Desk",
        false,
    ),
    (
        <Note as MarkupTyped>::MARKUP,
        "spark_ui_markup_xaml_tests::support::emitter::Note",
        false,
    ),
];
