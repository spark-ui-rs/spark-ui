use crate::controls::grid::Layout;
use spark_ui_base::collections::SparkList;
use spark_ui_base::{spark_markup_type, Ref};
use std::rc::Rc;

pub struct Setter;

spark_markup_type!(class Setter {
    namespace: "Fixture.Styling",
    handles: [Setter, Rc<Setter>, Option<Rc<Setter>>],
    this: Rc<Setter>,
    base: SparkList<Ref<crate::Border>>,
    interfaces: [Rc<dyn crate::media::IBrush>],
    generic: "SparkList`1" [Ref<crate::Border>],
    constructors: [() => Setter::empty],
    content: Value,
    notify_property_changed: Setter,
});

spark_markup_type!(static Layout {
    type_info: Layout,
    property_attributes: [Spacing: [ResolveByName]],
    methods: [static fn Reset() => Layout::reset],
});

spark_markup_type!(static Colors as "Colors" {
    namespace: "Fixture.Media",
    static_properties: [Red: u32 { get: Colors::red }],
});

// Two forms the macro does not have: the scanner reports each and reads nothing of it.
spark_markup_type!(record Odd { handles: [Odd] });
spark_markup_type!(class Other {
    handles: [Other],
    surprise: 1,
});
