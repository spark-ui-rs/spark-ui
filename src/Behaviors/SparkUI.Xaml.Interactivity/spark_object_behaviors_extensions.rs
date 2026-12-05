//! Port of the extensions of the reference that surface `Interaction.BehaviorsProperty` on the root
//! object class.

use crate::{BehaviorCollection, Interaction};
use spark_ui_base::{AttachedProperty, SparkObject};

/// Surfaces [`Interaction::behaviors_property`] directly on [`SparkObject`]: the static members
/// `SparkObject::behaviors_property()`, `SparkObject::get_behaviors(..)` and
/// `SparkObject::set_behaviors(..)` when this trait is in scope.
///
/// The first use of the members adds the root object class as an owner of the attached
/// property (the static constructor of the reference), so that markup can name it with the
/// inherited syntax of a property element (`<Border.Behaviors>`).
///
/// Deviation (DEVIATIONS.md, Behaviors): the reference declares the members as extension
/// members of the object class (`extension(SparkObject)`); a Rust trait implemented for the
/// root class gives the same calls.
pub trait SparkObjectBehaviorsExtensions {
    /// Exposes the behaviors attached property for consumers targeting [`SparkObject`].
    fn behaviors_property() -> &'static AttachedProperty<Option<BehaviorCollection>>;

    /// Delegates to [`Interaction::get_behaviors`].
    fn get_behaviors(obj: &SparkObject) -> BehaviorCollection;

    /// Delegates to [`Interaction::set_behaviors`].
    fn set_behaviors(obj: &SparkObject, value: Option<BehaviorCollection>);
}

/// The static constructor: `Interaction.BehaviorsProperty.AddOwner<SparkObject>()`, once per
/// thread (property definitions belong to their thread).
fn ensure_owner() {
    spark_ui_base::spark_thread_local! {
        static ADDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !ADDED.replace(true) {
        let _ = Interaction::behaviors_property().add_owner::<SparkObject>();
    }
}

impl SparkObjectBehaviorsExtensions for SparkObject {
    fn behaviors_property() -> &'static AttachedProperty<Option<BehaviorCollection>> {
        ensure_owner();
        Interaction::behaviors_property()
    }

    fn get_behaviors(obj: &SparkObject) -> BehaviorCollection {
        ensure_owner();
        Interaction::get_behaviors(obj)
    }

    fn set_behaviors(obj: &SparkObject, value: Option<BehaviorCollection>) {
        ensure_owner();
        Interaction::set_behaviors(obj, value)
    }
}
