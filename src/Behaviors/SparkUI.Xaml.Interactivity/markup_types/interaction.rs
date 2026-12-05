//! Markup metadata of `Interaction.cs`: the accessors of the attached property
//! `Interaction.Behaviors`.
//!
//! The getter is the one of the reference, which creates the collection when the object has none:
//! markup's property element syntax (`<Interaction.Behaviors>`) adds the behaviors to the
//! collection the getter returns. Declaring it replaces the plain accessor the type system
//! projects for the registered property, which only reads the value.

use crate::{BehaviorCollection, Interaction};
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
use spark_ui_base::spark_markup_type;
use spark_ui_base::{Ref, SparkObject};

spark_markup_type!(static Interaction {
    type_info: Interaction,
    methods: [
        static fn GetBehaviors(Ref<SparkObject>) -> BehaviorCollection => |obj: Ref<SparkObject>| Interaction::get_behaviors(&obj),
        static fn SetBehaviors(Ref<SparkObject>, Option<BehaviorCollection>) =>
            |obj: Ref<SparkObject>, value: Option<BehaviorCollection>| Interaction::set_behaviors(&obj, value),
    ],
});

/// The static types.
pub(super) const TYPES: &[&MarkupType] = &[<Interaction as MarkupTyped>::MARKUP];
