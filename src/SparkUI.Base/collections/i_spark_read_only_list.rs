use super::{CollectionChangedHandler, SparkList};
use crate::data::model::{INotifyCollectionChanged, INotifyPropertyChanged};
use std::rc::Rc;

/// A read-only notifying list.
///
/// The members of the read-only list contract it extends (count, indexer,
/// enumeration) are part of the trait, together with the typed form of the
/// collection changed event, which carries the items;
/// [`INotifyCollectionChanged`] is its untyped form.
pub trait ISparkReadOnlyList<T>: INotifyCollectionChanged + INotifyPropertyChanged {
    /// The number of items in the list.
    fn count(&self) -> usize;

    /// The item at `index`. Panics if out of range.
    fn get(&self, index: usize) -> T;

    /// The items, as a snapshot that stays unchanged if the list is
    /// modified (enumeration).
    fn snapshot(&self) -> Rc<Vec<T>>;

    /// Subscribes to changes. Returns a token for
    /// [`remove_collection_changed`](Self::remove_collection_changed).
    fn add_collection_changed(&self, handler: Rc<CollectionChangedHandler<T>>) -> u64;

    /// Unsubscribes a handler.
    fn remove_collection_changed(&self, token: u64) -> bool;
}

impl<T: Clone> ISparkReadOnlyList<T> for SparkList<T> {
    fn count(&self) -> usize {
        SparkList::count(self)
    }

    fn get(&self, index: usize) -> T {
        SparkList::get(self, index)
    }

    fn snapshot(&self) -> Rc<Vec<T>> {
        SparkList::snapshot(self)
    }

    fn add_collection_changed(&self, handler: Rc<CollectionChangedHandler<T>>) -> u64 {
        SparkList::add_collection_changed(self, handler)
    }

    fn remove_collection_changed(&self, token: u64) -> bool {
        SparkList::remove_collection_changed(self, token)
    }
}
