//! Port of `Core/DelayedLoadTrigger.cs`.

use spark_ui_base::reactive::IDisposable;
use spark_ui_base::threading::DispatcherTimer;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// Invokes its actions after the associated control is attached to the visual tree and a delay
/// elapses.
#[repr(C)]
pub struct DelayedLoadTrigger {
    base: StyledElementTriggerOfT,
    // The timer and the subscription of its tick (the reference removes its delegate).
    timer: RefCell<Option<(Rc<DispatcherTimer>, Rc<dyn IDisposable>)>>,
}

spark_class!(DelayedLoadTrigger: StyledElementTriggerOfT);
spark_class_info!(DelayedLoadTrigger {
    new: DelayedLoadTrigger::new
});
spark_ui_base::spark_impl_classes!(DelayedLoadTrigger: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl DelayedLoadTrigger {
        /// Identifies the `Delay` property.
        pub fn delay_property() -> StyledProperty<Duration> {
            SparkProperty::register::<DelayedLoadTrigger, _>("Delay", Duration::from_millis(500))
        }
    }
}

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for DelayedLoadTrigger {
        fn on_attached_to_visual_tree(this: &Self) {
            let timer = DispatcherTimer::new();
            timer.set_interval(this.delay());
            let trigger = this.to_ref().downgrade();
            let tick = timer.tick(move |_timer: &DispatcherTimer| {
                if let Some(trigger) = trigger.upgrade() {
                    trigger.on_tick();
                }
            });
            timer.start();

            // The reference replaces the field without stopping a running timer.
            *this.timer.borrow_mut() = Some((timer, tick));
        }

        fn on_detached_from_visual_tree(this: &Self) {
            this.dispose_timer();
        }
    }
}

impl DelayedLoadTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementTriggerOfT::construct(<Control as StaticType>::TYPE),
            timer: RefCell::new(None),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the delay before actions are executed.
    pub fn delay(&self) -> Duration {
        self.get_value(Self::delay_property())
    }

    pub fn set_delay(&self, value: Duration) {
        self.set_value(Self::delay_property(), value)
    }

    fn on_tick(&self) {
        self.execute(None);
        self.dispose_timer();
    }

    fn execute(&self, parameter: Option<&BoxedValue>) {
        if !self.is_enabled() {
            return;
        }

        let sender = self
            .associated_object()
            .map(|associated_object| Rc::new(associated_object) as BoxedValue);
        Interaction::execute_actions(sender.as_ref(), self.actions().as_ref(), parameter);
    }

    fn dispose_timer(&self) {
        let timer = self.timer.borrow_mut().take();
        if let Some((timer, tick)) = timer {
            tick.dispose();
            timer.stop();
        }
    }
}
