//! `SparkViewThreadInvoker` (ReactiveUI.Binding's integration, `...ViewThreadInvoker.cs`).

use crate::{SparkObjectHandles, SparkScheduler};
use spark_ui_base::{Ref, SparkObject};
use spark_ui_reactive::concurrency::IScheduler;
use spark_ui_reactive::disposables::Disposable;
use spark_ui_reactiveui::IViewThreadInvoker;
use std::any::Any;
use std::rc::Rc;

spark_ui_base::spark_thread_local! {
    /// The shared invoker (`Instance`).
    static INSTANCE: Rc<SparkViewThreadInvoker> = Rc::new(SparkViewThreadInvoker);
}

/// Routes the writes of the bindings to a spark-ui object onto the [`SparkScheduler`] of the
/// dispatcher that owns it (`SparkViewThreadInvoker`).
///
/// Deviation (DEVIATIONS.md, ReactiveUI controls): upstream derives from
/// `SequencerViewThreadInvoker<SparkObject, SparkScheduler>`, which claims the targets of the
/// type `SparkObject`; a spark-ui object comes in several untyped forms
/// ([`SparkObjectHandles::object_of`]), so the invoker implements the trait itself, with the same
/// members: the scheduler of a target is `SparkScheduler::for_dispatcher` of its dispatcher. The
/// shared instance is per thread, as the objects are.
#[derive(Debug, Default)]
pub struct SparkViewThreadInvoker;

impl SparkViewThreadInvoker {
    /// The shared instance, which the bindings route their writes to spark-ui objects through
    /// (`Instance`).
    pub fn instance() -> Rc<SparkViewThreadInvoker> {
        INSTANCE.with(Rc::clone)
    }

    /// The scheduler of the dispatcher that owns `target` (`SequencerFor`).
    pub fn sequencer_for(target: &SparkObject) -> Rc<SparkScheduler> {
        SparkScheduler::for_dispatcher(target.dispatcher())
    }

    /// `target` as a spark-ui object; anything else panics, as upstream's cast throws
    /// `InvalidCastException`.
    fn typed(target: &Rc<dyn Any>) -> Ref<SparkObject> {
        match SparkObjectHandles::object_of(&**target) {
            Some(object) => object,
            None => panic!("Unable to cast the target of a binding to SparkObject"),
        }
    }
}

impl IViewThreadInvoker for SparkViewThreadInvoker {
    /// Whether `target` is a spark-ui object (`Claims`).
    fn claims(&self, target: &Rc<dyn Any>) -> bool {
        SparkObjectHandles::object_of(&**target).is_some()
    }

    /// Whether the calling thread owns the dispatcher of `target` (`CheckAccess`).
    fn check_access(&self, target: &Rc<dyn Any>) -> bool {
        Self::sequencer_for(&Self::typed(target)).check_access()
    }

    /// Queues `callback` on the scheduler of the dispatcher of `target` (`Post`).
    fn post(&self, target: &Rc<dyn Any>, callback: Box<dyn FnOnce()>) {
        let sequencer = Self::sequencer_for(&Self::typed(target));
        let _ = sequencer.schedule(Box::new(move |_: &Rc<dyn IScheduler>| {
            callback();
            Disposable::empty()
        }));
    }
}
