//! Development identities do not become public names or retain controls.
use spark_ui_base::metadata::MarkupValue;
use spark_ui_base::{SparkObject, WeakRef};
use std::{cell::RefCell, collections::HashMap};
spark_ui_base::spark_thread_local! {
    static KEYS: RefCell<HashMap<usize, (WeakRef<SparkObject>, String)>> = RefCell::new(HashMap::new());
}
pub(crate) fn record(value: &MarkupValue, key: &str) {
    let Some(object) = value
        .as_ref()
        .and_then(|value| spark_ui_base::data::core::ValueTypes::as_object(&**value))
    else {
        return;
    };
    KEYS.with(|entries| {
        let mut entries = entries.borrow_mut();
        entries.retain(|_, (weak, _)| weak.upgrade().is_some());
        entries.insert(
            &*object as *const SparkObject as usize,
            (object.downgrade(), key.to_owned()),
        );
    });
}
pub fn key(object: &SparkObject) -> Option<String> {
    KEYS.with(|entries| {
        entries
            .borrow()
            .get(&(object as *const SparkObject as usize))
            .filter(|(weak, _)| weak.upgrade().is_some())
            .map(|(_, key)| key.clone())
    })
}
