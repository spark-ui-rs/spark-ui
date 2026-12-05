//! Markup metadata of the routed events of the grid (`RowDragStarted`, `RowDragOver`, `RowDrop`):
//! their typed routed event types and their arguments, which a document names when it attaches a
//! handler (`RowDragStarted="OnRowDragStarted"`).

use crate::{TreeDataGridRowDragEventArgs, TreeDataGridRowDragStartedEventArgs};
use spark_ui_base::interactivity::{IRoutedEventArgs, RoutedEvent};
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
use spark_ui_base::spark_markup_type;
use std::rc::Rc;

/// The typed routed event type `RoutedEvent<TEventArgs>` of the events of the grid.
pub(crate) struct RoutedEventOf<TEventArgs>(std::marker::PhantomData<TEventArgs>);

spark_markup_type!(class RoutedEventOf<TreeDataGridRowDragStartedEventArgs> as "RoutedEvent`1" {
    namespace: "SparkUI.Interactivity",
    handles: [RoutedEvent<TreeDataGridRowDragStartedEventArgs>, Option<RoutedEvent<TreeDataGridRowDragStartedEventArgs>>],
    base: RoutedEvent,
    generic: "RoutedEvent`1" [TreeDataGridRowDragStartedEventArgs],
});

spark_markup_type!(class RoutedEventOf<TreeDataGridRowDragEventArgs> as "RoutedEvent`1" {
    namespace: "SparkUI.Interactivity",
    handles: [RoutedEvent<TreeDataGridRowDragEventArgs>, Option<RoutedEvent<TreeDataGridRowDragEventArgs>>],
    base: RoutedEvent,
    generic: "RoutedEvent`1" [TreeDataGridRowDragEventArgs],
});

spark_markup_type!(class TreeDataGridRowDragStartedEventArgs {
    namespace: "SparkUI.Controls",
    handles: [TreeDataGridRowDragStartedEventArgs],
    this: Rc<dyn IRoutedEventArgs>,
    base: Rc<dyn IRoutedEventArgs>,
});

spark_markup_type!(class TreeDataGridRowDragEventArgs {
    namespace: "SparkUI.Controls",
    handles: [TreeDataGridRowDragEventArgs],
    this: Rc<dyn IRoutedEventArgs>,
    base: Rc<dyn IRoutedEventArgs>,
});

/// The types declared in this file.
pub(super) const TYPES: &[&MarkupType] = &[
    <RoutedEventOf<TreeDataGridRowDragStartedEventArgs> as MarkupTyped>::MARKUP,
    <RoutedEventOf<TreeDataGridRowDragEventArgs> as MarkupTyped>::MARKUP,
    <TreeDataGridRowDragStartedEventArgs as MarkupTyped>::MARKUP,
    <TreeDataGridRowDragEventArgs as MarkupTyped>::MARKUP,
];
