//! Application event sink; editing and focus behavior stay in the library.
use sparkboard_controls::{EnterActionRequestedEventArgs, OnScreenKeyboard};
use sparkboard_core::editor::EnterAction;
use spark_ui_base::{BoxedValue, SparkObject, SparkObjectImpl, Ref, metadata::MarkupAssembly};
use std::cell::{Cell, RefCell};

#[repr(C)]
pub struct Consumer {
    base: SparkObject,
    keyboard: RefCell<Option<Ref<OnScreenKeyboard>>>,
    pub enter_count: Cell<usize>,
    pub last_action: Cell<Option<EnterAction>>,
}
impl Consumer {
    pub fn new() -> Ref<Self> {
        spark_ui_base::instantiate(Self {
            base: SparkObject::construct(),
            keyboard: RefCell::new(None),
            enter_count: Cell::new(0),
            last_action: Cell::new(None),
        })
    }
    pub fn keyboard(&self) -> Option<Ref<OnScreenKeyboard>> {
        self.keyboard.borrow().clone()
    }
    pub fn set_keyboard(&self, value: Option<Ref<OnScreenKeyboard>>) {
        self.keyboard.replace(value);
    }
    pub fn on_enter(&self, _sender: Option<BoxedValue>, args: EnterActionRequestedEventArgs) {
        self.enter_count.set(self.enter_count.get() + 1);
        self.last_action.set(Some(args.action()));
        args.set_handled(true);
    }
    pub fn release(&self) {
        if let Some(keyboard) = self.keyboard.borrow_mut().take() {
            keyboard
                .release_native_subscriptions()
                .expect("release keyboard subscriptions");
        }
    }
}
spark_ui_base::spark_class!(Consumer:SparkObject);
spark_ui_base::spark_impl_classes!(Consumer:SparkObjectImpl);
spark_ui_base::spark_class_info!(Consumer {new:Consumer::new,markup:{
 properties:[Keyboard:Option<Ref<OnScreenKeyboard>>{get:|t:&Ref<Consumer>|t.keyboard(),set:|t:&Ref<Consumer>,v|t.set_keyboard(v)}],
 fields:[TypingWindow:std::time::Duration => || std::time::Duration::from_nanos(123_456_789),Rectangle:sparkboard_core::layouts::KeyRect => || sparkboard_core::layouts::KeyRect::new(1.25, 2.5, 80.5, 25.75)],
 methods:[fn OnEnter(Option<BoxedValue>,EnterActionRequestedEventArgs)=>(|t:&Ref<Consumer>,s,a|t.on_enter(s,a))]
}});
spark_ui_base::spark_rust_paths! {classes:[crate::consumer::Consumer],types:[],contracts:[],generics:[],generic_contracts:[]}
static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkBoard.Native.Consumer",
    crate_name: "sparkboard_native_consumer",
    xmlns_definitions: &[],
    xmlns_prefixes: &[],
    metadata: &[],
};
const NAMESPACES: &[(&str, &str)] = &[(
    "sparkboard_native_consumer::consumer",
    "SparkBoard.Native.Consumer",
)];
pub fn register_types() {
    spark_ui_base::TypeInfo::register_namespaces(NAMESPACES);
    spark_ui_base::TypeInfo::register_all(&[Consumer::TYPE]);
    MarkupAssembly::register(&ASSEMBLY);
    register_rust_paths();
}
