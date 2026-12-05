/// Validates the items added to a [`SparkList`](super::SparkList).
///
/// Internal to the framework in the managed original; public here so that
/// the classes of other crates can validate the items of their lists.
pub trait ISparkListItemValidator<T> {
    /// Validates an item before it is added; rejects it by panicking.
    fn validate(&self, item: &T);
}
