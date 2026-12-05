//! `SparkObjectReactiveExtensions` (`...ObjectReactiveExtensions.cs` of the integration): the
//! properties of a spark-ui object as signals, observers and observables at once.

use spark_ui_base::data::{BindingPriority, BindingValue};
use spark_ui_base::{
    BoxedValue, Ref, SparkObject, SparkObjectExtensions, SparkProperty, StyledProperty, StyledValue,
};
use spark_ui_system::{IDisposable, IObservable, IObserver, ObservableError};
use std::cell::Cell;
use std::fmt;
use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;

/// The properties of a spark-ui object as signals (`SparkObjectReactiveExtensions`): a signal
/// observes the property, as [`SparkObjectExtensions::get_observable`] does (the current value on
/// subscription, then each change), and sets the property to each value pushed into it.
///
/// The typed forms take a styled property; the `_untyped` forms take any registered property and
/// carry its values as [`BoxedValue`]s, which must hold the property's value type. The
/// `get_binding_subject` forms carry [`BindingValue`]s and set only the ones that hold a value.
/// Without a priority, values are set at [`BindingPriority::LocalValue`].
///
/// Deviation (DEVIATIONS.md, ReactiveUI controls): the overloads of `GetSubject` and
/// `GetBindingSubject` on a property and its typed form are named by their difference
/// (`_untyped`, `_with_priority`), and the signal is the `ISignal` of the `Primitives` flavour,
/// [`SparkPropertySignal`].
pub trait SparkObjectReactiveExtensions {
    /// A signal of `property` that sets it at [`BindingPriority::LocalValue`]
    /// (`GetSubject<T>(SparkProperty<T>)`).
    fn get_subject<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
    ) -> Rc<SparkPropertySignal<T>>;

    /// A signal of `property` that sets it at `priority`
    /// (`GetSubject<T>(SparkProperty<T>, BindingPriority)`).
    fn get_subject_with_priority<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<T>>;

    /// An untyped signal of `property` that sets it at [`BindingPriority::LocalValue`]
    /// (`GetSubject(SparkProperty)`).
    fn get_subject_untyped(
        &self,
        property: &'static SparkProperty,
    ) -> Rc<SparkPropertySignal<BoxedValue>>;

    /// An untyped signal of `property` that sets it at `priority`
    /// (`GetSubject(SparkProperty, BindingPriority)`).
    fn get_subject_untyped_with_priority(
        &self,
        property: &'static SparkProperty,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<BoxedValue>>;

    /// A signal of the binding values of `property` that sets it at [`BindingPriority::LocalValue`]
    /// (`GetBindingSubject<T>(SparkProperty<T>)`).
    fn get_binding_subject<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
    ) -> Rc<SparkPropertySignal<BindingValue<T>>>;

    /// A signal of the binding values of `property` that sets it at `priority`
    /// (`GetBindingSubject<T>(SparkProperty<T>, BindingPriority)`).
    fn get_binding_subject_with_priority<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<BindingValue<T>>>;

    /// An untyped signal of the binding values of `property` that sets it at
    /// [`BindingPriority::LocalValue`] (`GetBindingSubject(SparkProperty)`).
    fn get_binding_subject_untyped(
        &self,
        property: &'static SparkProperty,
    ) -> Rc<SparkPropertySignal<BindingValue<BoxedValue>>>;

    /// An untyped signal of the binding values of `property` that sets it at `priority`
    /// (`GetBindingSubject(SparkProperty, BindingPriority)`).
    fn get_binding_subject_untyped_with_priority(
        &self,
        property: &'static SparkProperty,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<BindingValue<BoxedValue>>>;
}

impl SparkObjectReactiveExtensions for SparkObject {
    fn get_subject<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
    ) -> Rc<SparkPropertySignal<T>> {
        self.get_subject_with_priority(property, BindingPriority::LocalValue)
    }

    fn get_subject_with_priority<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<T>> {
        let target: Ref<SparkObject> = self.to_ref();
        SparkPropertySignal::new(
            move |value: T| {
                let _ = target.set_value_with_priority(property, value, priority);
            },
            self.get_observable(property),
        )
    }

    fn get_subject_untyped(
        &self,
        property: &'static SparkProperty,
    ) -> Rc<SparkPropertySignal<BoxedValue>> {
        self.get_subject_untyped_with_priority(property, BindingPriority::LocalValue)
    }

    fn get_subject_untyped_with_priority(
        &self,
        property: &'static SparkProperty,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<BoxedValue>> {
        let target: Ref<SparkObject> = self.to_ref();
        SparkPropertySignal::new(
            move |value: BoxedValue| {
                let _ = target.set_value_untyped(property, (*value).as_any(), priority);
            },
            self.get_observable_untyped(property),
        )
    }

    fn get_binding_subject<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
    ) -> Rc<SparkPropertySignal<BindingValue<T>>> {
        self.get_binding_subject_with_priority(property, BindingPriority::LocalValue)
    }

    fn get_binding_subject_with_priority<T: StyledValue>(
        &self,
        property: &'static StyledProperty<T>,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<BindingValue<T>>> {
        let target: Ref<SparkObject> = self.to_ref();
        SparkPropertySignal::new(
            move |value: BindingValue<T>| {
                if !value.has_value() {
                    return;
                }
                let _ = target.set_value_with_priority(property, value.value().clone(), priority);
            },
            self.get_binding_observable(property),
        )
    }

    fn get_binding_subject_untyped(
        &self,
        property: &'static SparkProperty,
    ) -> Rc<SparkPropertySignal<BindingValue<BoxedValue>>> {
        self.get_binding_subject_untyped_with_priority(property, BindingPriority::LocalValue)
    }

    fn get_binding_subject_untyped_with_priority(
        &self,
        property: &'static SparkProperty,
        priority: BindingPriority,
    ) -> Rc<SparkPropertySignal<BindingValue<BoxedValue>>> {
        let target: Ref<SparkObject> = self.to_ref();
        SparkPropertySignal::new(
            move |value: BindingValue<BoxedValue>| {
                if !value.has_value() {
                    return;
                }
                let boxed: &BoxedValue = value.value();
                let _ = target.set_value_untyped(property, (**boxed).as_any(), priority);
            },
            self.get_binding_observable_untyped(property),
        )
    }
}

/// A property of a spark-ui object as a signal: an observer whose values `on_next` handles, and the
/// observable of the property (`SparkPropertySignal<T>`).
///
/// It counts its observers ([`has_observers`](Self::has_observers)); it is disposed by its
/// completion, by an error or by [`dispose`](IDisposable::dispose), after which the values pushed
/// into it are dropped.
pub struct SparkPropertySignal<T> {
    on_next: Box<dyn Fn(T)>,
    observable: Rc<dyn IObservable<T>>,
    observer_count: Rc<Cell<usize>>,
    is_disposed: Cell<bool>,
}

impl<T> fmt::Debug for SparkPropertySignal<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SparkPropertySignal")
            .field("observer_count", &self.observer_count.get())
            .field("is_disposed", &self.is_disposed.get())
            .finish_non_exhaustive()
    }
}

impl<T: 'static> SparkPropertySignal<T> {
    /// The signal that hands the values pushed into it to `on_next` and whose observers subscribe
    /// to `observable` (`SparkPropertySignal<T>(Action<T>, IObservable<T>)`).
    pub fn new(on_next: impl Fn(T) + 'static, observable: Rc<dyn IObservable<T>>) -> Rc<Self> {
        Rc::new(Self {
            on_next: Box::new(on_next),
            observable,
            observer_count: Rc::new(Cell::new(0)),
            is_disposed: Cell::new(false),
        })
    }

    /// Whether the signal has been disposed (`IsDisposed`).
    pub fn is_disposed(&self) -> bool {
        self.is_disposed.get()
    }

    /// Whether observers are subscribed (`HasObservers`).
    pub fn has_observers(&self) -> bool {
        self.observer_count.get() > 0
    }
}

impl<T: 'static> IObserver<T> for SparkPropertySignal<T> {
    /// Hands `value` to the signal's action, unless the signal is disposed (`OnNext`).
    fn on_next(&self, value: T) {
        if self.is_disposed.get() {
            return;
        }
        (self.on_next)(value);
    }

    /// Disposes the signal and raises `error` again (`OnError`).
    // Deviation (DEVIATIONS.md, ReactiveUI controls): an error is never null; it is raised again as
    // a panic, the port's form of the exception upstream throws.
    fn on_error(&self, error: ObservableError) {
        self.is_disposed.set(true);
        panic!("{error}");
    }

    /// Disposes the signal (`OnCompleted`).
    fn on_completed(&self) {
        self.is_disposed.set(true);
    }
}

impl<T: 'static> IObservable<T> for SparkPropertySignal<T> {
    /// Subscribes `observer` to the property, counting it until the subscription is disposed; the
    /// count is restored when subscribing panics (`Subscribe`).
    fn subscribe(&self, observer: Rc<dyn IObserver<T>>) -> Rc<dyn IDisposable> {
        self.observer_count.set(self.observer_count.get() + 1);
        // Boundary (#567): subscribing runs the observer of the caller; the count is restored
        // before its panic is raised again (the try/catch of the reference).
        let subscribed =
            panic::catch_unwind(AssertUnwindSafe(|| self.observable.subscribe(observer)));
        let subscription = match subscribed {
            Ok(subscription) => subscription,
            Err(payload) => {
                self.observer_count.set(self.observer_count.get() - 1);
                panic::resume_unwind(payload);
            }
        };
        Rc::new(SignalSubscription {
            subscription,
            observer_count: self.observer_count.clone(),
            disposed: Cell::new(false),
        })
    }
}

impl<T: 'static> IDisposable for SparkPropertySignal<T> {
    /// Disposes the signal (`Dispose`, which completes it).
    fn dispose(&self) {
        self.on_completed();
    }
}

/// The subscription of an observer of a [`SparkPropertySignal`]: disposing it ends the
/// subscription to the property and uncounts the observer, once.
struct SignalSubscription {
    subscription: Rc<dyn IDisposable>,
    observer_count: Rc<Cell<usize>>,
    disposed: Cell<bool>,
}

impl IDisposable for SignalSubscription {
    fn dispose(&self) {
        if self.disposed.replace(true) {
            return;
        }
        self.subscription.dispose();
        self.observer_count
            .set(self.observer_count.get().saturating_sub(1));
    }
}
