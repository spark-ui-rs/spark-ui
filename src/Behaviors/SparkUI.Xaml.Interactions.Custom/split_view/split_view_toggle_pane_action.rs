//! Port of `SplitView/SplitViewTogglePaneAction.cs`.

use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::SplitView;
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Toggles the [`is_pane_open`](SplitView::is_pane_open) state of a [`SplitView`] when executed.
#[repr(C)]
pub struct SplitViewTogglePaneAction {
    base: StyledElementAction,
}

spark_class!(SplitViewTogglePaneAction: StyledElementAction);
spark_class_info!(SplitViewTogglePaneAction {
    new: SplitViewTogglePaneAction::new,
    markup: {
        property_attributes: [
            TargetSplitView: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(SplitViewTogglePaneAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl SplitViewTogglePaneAction {
        /// Identifies the `TargetSplitView` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the action does not own the split view, so the
        /// value is an element reference.
        pub fn target_split_view_property() -> StyledProperty<Option<ElementRef<SplitView>>> {
            ValueTypes::register_element_ref::<SplitView>();
            SparkProperty::register::<SplitViewTogglePaneAction, _>("TargetSplitView", None)
        }
    }
}

impl StyledElementActionImpl for SplitViewTogglePaneAction {
    fn execute(
        this: &Self,
        sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        let split_view = match this.target_split_view() {
            Some(split_view) => Some(split_view),
            None => crate::part_c::sender_as::<SplitView>(sender),
        };
        let Some(split_view) = split_view else {
            return Some(Rc::new(false));
        };

        split_view.set_is_pane_open(!split_view.is_pane_open());
        Some(Rc::new(true))
    }
}

impl SplitViewTogglePaneAction {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementAction::construct(),
        }
    }

    /// Creates an action.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the target [`SplitView`]. If not set, the sender is used. This is a property
    /// of the object model; markup resolves a name given for it to the named split view.
    pub fn target_split_view(&self) -> Option<Ref<SplitView>> {
        ElementRef::resolve(&self.get_value(Self::target_split_view_property()))
    }

    pub fn set_target_split_view(&self, value: impl Into<Nullable<SplitView>>) {
        self.set_value(
            Self::target_split_view_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }
}
