//! Property paths through the properties of spark-ui objects.
//!
//! Not an upstream file. Upstream writes `x => x.NameBox.Text` and observes the step `Text` of the
//! `TextBox` through the property system, because the observer of `SparkObject`s has the
//! highest affinity for it. A spark-ui object is held as a handle `Ref<T>`, not as an `Rc` of a
//! type that raises `PropertyChanged`, so its steps are written with [`spark_property`] (or the
//! macro [`spark_prop!`](crate::spark_prop)) and joined to the path of a view with
//! [`PropertyPath::then`]:
//!
//! ```ignore
//! let text = prop!(MyView => name_box).then(spark_prop!(TextBox => text));
//! ```
//!
//! The step gives the object as its owner ([`spark_property_owner`]), so that
//! [`SparkObjectObservableForProperty`](crate::SparkObjectObservableForProperty) observes it, and
//! the path observes the registered property of that name itself.

use crate::SparkObjectHandles;
use spark_ui_base::{
    ObjectType, Ref, SparkObject, SparkPropertyChangedEventArgs, SparkPropertyRegistry, Upcast,
};
use spark_ui_system::component_model::{PropertyOwner, PropertyPath};
use spark_ui_system::IDisposable;
use std::rc::Rc;

/// The owner of the properties of `object`, as a step of a path gives it to the property observers
/// chosen at run time: the object as its untyped handle, without a `PropertyChanged` notification.
pub fn spark_property_owner<T: ObjectType>(object: &Ref<T>) -> PropertyOwner {
    PropertyOwner {
        object: Some(SparkObjectHandles::handle_of(object)),
        notify: None,
    }
}

/// A path of the property `name` of a spark-ui object of class `T`, read with `get`: its step gives
/// the object as its owner ([`spark_property_owner`]), and the path observes the change of the
/// registered property of that name.
pub fn spark_property<T: ObjectType, V: 'static>(
    name: impl Into<String>,
    get: impl Fn(&Ref<T>) -> V + 'static,
) -> PropertyPath<Ref<T>, V> {
    let name: String = name.into();
    let watched = name.clone();
    PropertyPath::owned_property(
        name,
        get,
        spark_property_owner::<T>,
        move |source: &Ref<T>, changed: Rc<dyn Fn()>| {
            observe_spark_property(Upcast::<SparkObject>::upcast(&**source), &watched, changed)
        },
    )
}

/// Runs `changed` each time the registered property `name` of `object` changes, until the result
/// is disposed; a property the class does not register is never observed.
pub fn observe_spark_property(
    object: &SparkObject,
    name: &str,
    changed: Rc<dyn Fn()>,
) -> Rc<dyn IDisposable> {
    let property = if name.contains('.') {
        None
    } else {
        SparkPropertyRegistry::instance().find_registered_for(object, name)
    };
    match property {
        Some(property) => {
            object.property_changed(move |args: &SparkPropertyChangedEventArgs<'_>| {
                if args.property() == property {
                    changed();
                }
            })
        }
        None => spark_ui_reactive::disposables::Disposable::empty(),
    }
}

/// A [`PropertyPath`] of one property of a spark-ui object (`x => x.Text` on a control).
///
/// `spark_prop!(TextBox => text)` is the path of the getter `text` of a `Ref<TextBox>`; its
/// property name is the getter's in PascalCase, or the one given with `as "Name"`.
#[macro_export]
macro_rules! spark_prop {
    ($type_:ty => $getter:ident $(as $name:literal)?) => {
        $crate::spark_property::<$type_, _>(
            $crate::spark_prop!(@name $getter $($name)?),
            |source: &$crate::__private::Ref<$type_>| source.$getter(),
        )
    };
    (@name $getter:ident $name:literal) => { $name };
    (@name $getter:ident) => { $crate::__private::property_name_of(::std::stringify!($getter)) };
}
