//! Port of `Core/ResourcesChangedBehavior.cs` (`ResourcesChangedBehavior<T>`).

use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    spark_class, SparkObjectImpl, StaticType, StyledElement, StyledElementImpl, TypeInfo,
};
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehavior, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::cell::RefCell;
use std::rc::Rc;

/// A base class for behaviors using ResourcesChanged event.
///
/// The class is abstract. The type argument `T` of the reference (a styled element) is the runtime
/// type passed to [`construct`](Self::construct) (see
/// [`BehaviorOfT`](spark_ui_xaml_interactivity::BehaviorOfT)).
#[repr(C)]
pub struct ResourcesChangedBehavior {
    base: DisposingBehavior,
    disposable: RefCell<Option<Rc<dyn IDisposable>>>,
}

spark_class! {
    ResourcesChangedBehavior: DisposingBehavior,
    virtuals ResourcesChangedBehaviorImpl: DisposingBehaviorImpl {
        /// Called when the `ResourcesChanged` event of the associated object is raised.
        ///
        /// Returns a disposable resource to be disposed when the behavior is detached.
        fn on_resources_changed_event_override(this) -> Rc<dyn IDisposable>;
    }
}

spark_ui_base::spark_impl_classes!(ResourcesChangedBehavior: SparkObjectImpl, StyledElementImpl);

impl ResourcesChangedBehaviorImpl for ResourcesChangedBehavior {
    fn on_resources_changed_event_override(_this: &Self) -> Rc<dyn IDisposable> {
        panic!("ResourcesChangedBehavior is abstract: 'on_resources_changed_event_override' must be implemented by the deriving class")
    }
}

spark_ui_base::spark_overrides! {
    impl DisposingBehaviorImpl for ResourcesChangedBehavior {
        fn on_attached_override(this: &Self) -> Rc<dyn IDisposable> {
            let behavior = this.to_ref().downgrade();
            DisposableAction::create(move || {
                if let Some(behavior) = behavior.upgrade() {
                    behavior.on_delayed_dispose();
                }
            })
        }
    }
}

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for ResourcesChangedBehavior {
        fn on_resources_changed_event(this: &Self) {
            // The reference replaces the resource without disposing the previous one.
            let disposable = this.on_resources_changed_event_override();
            *this.disposable.borrow_mut() = Some(disposable);
        }
    }
}

impl ResourcesChangedBehavior {
    /// Creates the class data for behaviors attached to objects of `associated_type` (the `T` of
    /// the reference); see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(associated_type: &'static TypeInfo) -> Self {
        debug_assert!(
            <StyledElement as StaticType>::TYPE.is_assignable_from(associated_type),
            "the associated type of a ResourcesChangedBehavior is a styled element"
        );
        Self {
            base: DisposingBehavior::construct(associated_type),
            disposable: RefCell::new(None),
        }
    }

    fn on_delayed_dispose(&self) {
        let disposable = self.disposable.borrow_mut().take();
        if let Some(disposable) = disposable {
            disposable.dispose();
        }
    }
}
