//! `TreeDataGridRowLifecycleTests.cs`.

use super::support::start_app;
use crate::primitives::{TreeDataGridRow, TreeDataGridRowImpl, TreeDataGridRowUnrealizeReason};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, Ref, SparkObjectImpl, StyledElementImpl, VisualImpl,
};
use spark_ui_controls::primitives::TemplatedControlImpl;
use spark_ui_controls::ControlImpl;
use std::cell::RefCell;

/// `RecordingRow`: a row that records its lifecycle hooks.
#[repr(C)]
struct RecordingRow {
    base: TreeDataGridRow,
    events: RefCell<Vec<String>>,
}

spark_class!(RecordingRow: TreeDataGridRow);
spark_ui_base::spark_impl_classes!(
    RecordingRow: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl
);

impl TreeDataGridRowImpl for RecordingRow {
    fn on_realized(this: &Self, row_index: i32) {
        this.events
            .borrow_mut()
            .push(format!("realized:{row_index}:{}", this.row_index()));
    }

    fn on_row_index_changed(this: &Self, old_row_index: i32, new_row_index: i32) {
        this.events.borrow_mut().push(format!(
            "index:{old_row_index}:{new_row_index}:{}",
            this.row_index()
        ));
    }

    fn on_unrealizing(this: &Self, row_index: i32, reason: TreeDataGridRowUnrealizeReason) {
        this.events.borrow_mut().push(format!(
            "unrealizing:{row_index}:{reason}:{}",
            this.row_index()
        ));
    }
}

impl RecordingRow {
    fn new() -> Ref<Self> {
        instantiate(Self {
            base: TreeDataGridRow::construct(),
            events: RefCell::new(Vec::new()),
        })
    }

    fn events(&self) -> Vec<String> {
        self.events.borrow().clone()
    }
}

#[test]
fn derived_row_receives_synchronous_lifecycle_hooks() {
    let _app = start_app();
    let target = RecordingRow::new();

    target.realize(None, None, None, None, 4);
    target.update_index(7);
    target.unrealize();

    assert_eq!(
        vec!["realized:4:4", "index:4:7:7", "unrealizing:7:Recycle:7"],
        target.events()
    );
    assert_eq!(-1, target.row_index());
}

#[test]
fn item_removal_is_distinguished_from_recycling() {
    let _app = start_app();
    let target = RecordingRow::new();

    target.realize(None, None, None, None, 2);
    target.unrealize_on_item_removed();

    assert_eq!(
        vec!["realized:2:2", "unrealizing:2:ItemRemoved:2"],
        target.events()
    );
    assert_eq!(-1, target.row_index());
}
