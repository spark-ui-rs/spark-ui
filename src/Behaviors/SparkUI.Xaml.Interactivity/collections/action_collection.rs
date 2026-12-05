//! Port of `Collections/ActionCollection.cs`.

use crate::IAction;
use spark_ui_base::collections::{
    NotifyCollectionChangedAction, NotifyCollectionChangedEventArgs, SparkList, WeakSparkList,
};
use spark_ui_base::utilities::WeakEventSender;
use spark_ui_base::{Ref, SparkObject};
use std::ops::Deref;
use std::rc::Rc;

/// Represents a collection of [`IAction`]s.
///
/// The collection is a notifying list of objects (`SparkList<SparkObject>`); every item must be
/// an action. It is a reference object: clones refer to the same collection and compare by
/// identity.
#[derive(Clone, PartialEq)]
pub struct ActionCollection(SparkList<Ref<SparkObject>>);

spark_ui_base::styled_value!(ActionCollection);

impl ActionCollection {
    /// Initializes a new instance of the [`ActionCollection`] class.
    pub fn new() -> Self {
        let list: SparkList<Ref<SparkObject>> = SparkList::new();
        let weak = list.downgrade_sender();
        list.add_collection_changed(Rc::new(
            move |e: &NotifyCollectionChangedEventArgs<'_, Ref<SparkObject>>| {
                Self::action_collection_collection_changed(&weak, e);
            },
        ));
        Self(list)
    }

    /// The list of the collection.
    pub fn list(&self) -> &SparkList<Ref<SparkObject>> {
        &self.0
    }

    fn action_collection_collection_changed(
        this: &WeakSparkList<Ref<SparkObject>>,
        event_args: &NotifyCollectionChangedEventArgs<'_, Ref<SparkObject>>,
    ) {
        match event_args.action {
            NotifyCollectionChangedAction::Reset => {
                if let Some(this) =
                    <SparkList<Ref<SparkObject>> as WeakEventSender>::upgrade_sender(this)
                {
                    for item in this.snapshot().iter() {
                        Self::verify_type(Some(item));
                    }
                }
            }
            NotifyCollectionChangedAction::Add | NotifyCollectionChangedAction::Replace => {
                let changed_item = event_args.new_items.first();
                Self::verify_type(changed_item);
            }
            _ => {}
        }
    }

    fn verify_type(item: Option<&Ref<SparkObject>>) {
        let Some(item) = item else {
            return;
        };

        if <dyn IAction>::of(item).is_none() {
            panic!("Only IAction types are supported in an ActionCollection.");
        }
    }
}

impl Default for ActionCollection {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for ActionCollection {
    type Target = SparkList<Ref<SparkObject>>;

    fn deref(&self) -> &SparkList<Ref<SparkObject>> {
        &self.0
    }
}

impl std::fmt::Debug for ActionCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ActionCollection({})", self.0.count())
    }
}
