//! Port of `Window/WindowStateTrigger.cs`.

use crate::{AttachedToVisualTreeTriggerBase, AttachedToVisualTreeTriggerBaseImpl};
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::reactive::{IDisposable, ObservableExt, Subscription};
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObject, SparkObjectExtensions, SparkObjectImpl, SparkProperty, StaticType,
    StyledElementImpl, StyledProperty,
};
use spark_ui_controls::{Control, TopLevel, Window, WindowState};
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingTriggerImpl, Interaction, StyledElementBehaviorImpl,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Executes actions when the window state matches the specified value.
///
/// The state is the parameter of the actions.
#[repr(C)]
pub struct WindowStateTrigger {
    base: AttachedToVisualTreeTriggerBase,
    subscription: RefCell<Option<Subscription>>,
}

spark_class!(WindowStateTrigger: AttachedToVisualTreeTriggerBase);
spark_class_info!(WindowStateTrigger {
    new: WindowStateTrigger::new,
    markup: {
        property_attributes: [
            Window: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(
    WindowStateTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
);

spark_properties! {
    impl WindowStateTrigger {
        /// Identifies the `Window` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the trigger does not own the window, so the
        /// value is an element reference.
        pub fn window_property() -> StyledProperty<Option<ElementRef<Window>>> {
            ValueTypes::register_element_ref::<Window>();
            SparkProperty::register::<WindowStateTrigger, _>("Window", None)
        }

        /// Identifies the `State` property.
        pub fn state_property() -> StyledProperty<WindowState> {
            SparkProperty::register::<WindowStateTrigger, _>("State", WindowState::Normal)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeTriggerBaseImpl for WindowStateTrigger {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let window = match this.window() {
                Some(window) => Some(window),
                None => {
                    let associated_object = this.associated_object_as::<Control>();
                    TopLevel::get_top_level(associated_object.as_deref().map(crate::part_c::control_as_visual))
                        .and_then(|top_level| top_level.cast::<Window>())
                }
            };
            let Some(window) = window else {
                return DisposableAction::empty();
            };

            let trigger = this.to_ref().downgrade();
            let window_object: &SparkObject = &window;
            let subscription = SparkObjectExtensions::get_observable(window_object, Window::window_state_property())
                .subscribe_fn_guard(move |state: WindowState| {
                    if let Some(trigger) = trigger.upgrade() {
                        trigger.on_state_changed(state);
                    }
                });
            *this.subscription.borrow_mut() = Some(subscription);
            this.on_state_changed(window.window_state());

            let trigger = this.to_ref().downgrade();
            DisposableAction::create(move || {
                if let Some(trigger) = trigger.upgrade() {
                    drop(trigger.subscription.take());
                }
            })
        }
    }
}

impl WindowStateTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeTriggerBase::construct(<Control as StaticType>::TYPE),
            subscription: RefCell::new(None),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the window. If not set, the visual root window is used. Markup resolves a name
    /// given for it to the named window.
    pub fn window(&self) -> Option<Ref<Window>> {
        ElementRef::resolve(&self.get_value(Self::window_property()))
    }

    pub fn set_window(&self, value: impl Into<Nullable<Window>>) {
        self.set_value(
            Self::window_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }

    /// Gets or sets the window state to trigger on. This is a property of the object model.
    pub fn state(&self) -> WindowState {
        self.get_value(Self::state_property())
    }

    pub fn set_state(&self, value: WindowState) {
        self.set_value(Self::state_property(), value)
    }

    fn on_state_changed(&self, state: WindowState) {
        if !self.is_enabled() || state != self.state() {
            return;
        }

        let trigger: Ref<WindowStateTrigger> = self.to_ref();
        Dispatcher::ui_thread().post_local(
            move || {
                let sender = trigger
                    .associated_object()
                    .map(|associated_object| Rc::new(associated_object) as BoxedValue);
                let parameter: BoxedValue = Rc::new(state);
                Interaction::execute_actions(
                    sender.as_ref(),
                    trigger.actions().as_ref(),
                    Some(&parameter),
                );
            },
            DispatcherPriority::DEFAULT,
        );
    }
}
