//! Observable collections.

mod i_spark_dictionary;
mod i_spark_list;
mod i_spark_list_item_validator;
mod i_spark_read_only_dictionary;
mod i_spark_read_only_list;
mod notify_collection_changed_extensions;
mod spark_dictionary;
mod spark_dictionary_extensions;
mod spark_list;
mod spark_list_extensions;

pub use i_spark_dictionary::ISparkDictionary;
pub use i_spark_list::ISparkList;
pub use i_spark_list_item_validator::ISparkListItemValidator;
pub use i_spark_read_only_dictionary::ISparkReadOnlyDictionary;
pub use i_spark_read_only_list::ISparkReadOnlyList;
pub use notify_collection_changed_extensions::NotifyCollectionChangedExtensions;
pub use spark_dictionary::{SparkDictionary, WeakSparkDictionary};
pub use spark_dictionary_extensions::SparkDictionaryExtensions;
pub use spark_list::{
    CollectionChangedHandler, NotifyCollectionChangedAction, NotifyCollectionChangedEventArgs,
    ResetBehavior, SharedNotifyCollectionChangedEventArgs, SparkList, WeakSparkList,
};
pub use spark_list_extensions::SparkListExtensions;
