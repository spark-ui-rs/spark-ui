//! Port of `SplitView/SplitViewPaneOpeningTrigger.cs`.

use spark_ui_base::interactivity::{
    CancelRoutedEventArgs, IRoutedEventArgs, Interactive, RoutedEventHandlerToken,
};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StaticType,
    StyledElementImpl,
};
use spark_ui_controls::SplitView;
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::cell::Cell;
use std::rc::Rc;

/// Executes actions when the [`PaneOpening`](SplitView::pane_opening_event) event is raised.
///
/// The args of the event are the parameter of the actions.
#[repr(C)]
pub struct SplitViewPaneOpeningTrigger {
    base: StyledElementTriggerOfT,
    handler: Cell<Option<RoutedEventHandlerToken>>,
}

spark_class!(SplitViewPaneOpeningTrigger: StyledElementTriggerOfT);
spark_class_info!(SplitViewPaneOpeningTrigger {
    new: SplitViewPaneOpeningTrigger::new
});
spark_ui_base::spark_impl_classes!(SplitViewPaneOpeningTrigger: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for SplitViewPaneOpeningTrigger {
        fn on_attached_to_visual_tree(this: &Self) {
            if let Some(associated_object) = this.associated_object_as::<SplitView>() {
                let trigger = this.to_ref().downgrade();
                let token = associated_object.pane_opening(move |_sender: &Interactive, e: &CancelRoutedEventArgs| {
                    if let Some(trigger) = trigger.upgrade() {
                        trigger.on_pane_opening(e);
                    }
                });
                this.remove_handler();
                this.handler.set(Some(token));
            }
        }

        fn on_detached_from_visual_tree(this: &Self) {
            this.remove_handler();
        }
    }
}

impl SplitViewPaneOpeningTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementTriggerOfT::construct(<SplitView as StaticType>::TYPE),
            handler: Cell::new(None),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    // The handler is removed by its token (a closure has no identity to remove it by, as the
    // reference removes its method).
    fn remove_handler(&self) {
        let Some(token) = self.handler.take() else {
            return;
        };
        if let Some(associated_object) = self.associated_object_as::<SplitView>() {
            associated_object.remove_handler(SplitView::pane_opening_event(), token);
        }
    }

    fn on_pane_opening(&self, e: &CancelRoutedEventArgs) {
        // The args are the parameter of the actions (a shared handle to the live args).
        let parameter: BoxedValue = Rc::new(IRoutedEventArgs::share(e));
        self.execute(Some(&parameter));
    }

    fn execute(&self, parameter: Option<&BoxedValue>) {
        if !self.is_enabled() {
            return;
        }

        if let Some(associated_object) = self.associated_object() {
            let sender: BoxedValue = Rc::new(associated_object);
            Interaction::execute_actions(Some(&sender), self.actions().as_ref(), parameter);
        }
    }
}
