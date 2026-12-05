//! Markup metadata of the plain (non object-model) classes and of the
//! collections of this crate that markup can name, construct or add to.
//!
//! A collection is a shared handle: the type itself is the handle.

use super::classes::RoutedEventOf;
use crate::animation::{ColorKeyFrame, DoubleKeyFrame, ObjectKeyFrame, PointKeyFrame, Timeline};
use crate::documents::{Inline, InlineCollection};
use crate::primitives::popup_positioning::{
    CustomPopupPlacement, PopupAnchor, PopupGravity, PopupPositionerConstraintAdjustment,
};
use crate::primitives::CustomPopupPlacementCallbackValue;
use crate::templates::{DataTemplates, IDataTemplate};
use crate::ScrollChangedEventArgs;
use crate::{
    ColumnDefinition, ColumnDefinitions, Control, Controls, ItemCollection, RowDefinition,
    RowDefinitions, TrayIcon, TrayIcons, WindowIcon,
};
use crate::{
    ItemsSourceView, NativeMenuItemBase, Page, StateTriggerBase, SwipeItem, TableViewColumn,
    VisualState, VisualStateGroup, VisualTransition,
};
use spark_ui_base::animation::SignedDuration;
use spark_ui_base::collections::SparkList;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::interactivity::{IRoutedEventArgs, RoutedEvent};
use spark_ui_base::metadata::{MarkupDelegate, MarkupType, MarkupTyped};
use spark_ui_base::spark_markup_type;
use spark_ui_base::Vector;
use spark_ui_base::{BoxedValue, Point, Rect, Ref, Size, Thickness, Visual};
use std::cell::RefCell;
use std::rc::Rc;

/// `SparkList<T>.Capacity`.
fn list_capacity<T: Clone>(list: &SparkList<T>) -> i32 {
    i32::try_from(list.capacity()).unwrap_or(i32::MAX)
}

/// The setter of `SparkList<T>.Capacity`: a capacity below the number of
/// items is an error, as in the managed original.
fn set_list_capacity<T: Clone>(list: &SparkList<T>, capacity: i32) -> Result<(), &'static str> {
    match usize::try_from(capacity) {
        Ok(capacity) if capacity >= list.count() => Ok(list.set_capacity(capacity)),
        _ => Err("capacity was less than the current size."),
    }
}

// SparkUI.Controls

spark_markup_type!(class Controls {
    namespace: "SparkUI.Controls",
    handles: [Controls, Option<Controls>],
    base: SparkList<Ref<Control>>,
    constructors: [() => Controls::new],
    methods: [fn Add(Ref<Control>) => |controls: &Controls, item: Ref<Control>| controls.add(item)],
});

spark_markup_type!(class RowDefinitions {
    namespace: "SparkUI.Controls",
    handles: [RowDefinitions, Option<RowDefinitions>],
    base: SparkList<Ref<RowDefinition>>,
    parse: RowDefinitions::parse,
    constructors: [
        () => RowDefinitions::new,
        try (String) => |s: String| RowDefinitions::parse(&s),
    ],
    methods: [fn Add(Ref<RowDefinition>) => |definitions: &RowDefinitions, item: Ref<RowDefinition>| definitions.add(item)],
    // Declared on the base class of the definition lists in the managed original.
    attributes: [SparkList(Separators = [",", " "])],
});

spark_markup_type!(class ColumnDefinitions {
    namespace: "SparkUI.Controls",
    handles: [ColumnDefinitions, Option<ColumnDefinitions>],
    base: SparkList<Ref<ColumnDefinition>>,
    parse: ColumnDefinitions::parse,
    constructors: [
        () => ColumnDefinitions::new,
        try (String) => |s: String| ColumnDefinitions::parse(&s),
    ],
    methods: [
        fn Add(Ref<ColumnDefinition>) =>
            |definitions: &ColumnDefinitions, item: Ref<ColumnDefinition>| definitions.add(item),
    ],
    // Declared on the base class of the definition lists in the managed original.
    attributes: [SparkList(Separators = [",", " "])],
});

spark_markup_type!(class ItemCollection {
    namespace: "SparkUI.Controls",
    handles: [ItemCollection, Option<ItemCollection>],
    methods: [fn Add(Option<BoxedValue>) -> i32 => |items: &ItemCollection, item: Option<BoxedValue>| items.add(item)],
});

// The tray icons of an application (the value of `TrayIcon.Icons`).
spark_markup_type!(class TrayIcons {
    namespace: "SparkUI.Controls",
    handles: [Rc<TrayIcons>, Option<Rc<TrayIcons>>],
    this: Rc<TrayIcons>,
    base: SparkList<Ref<TrayIcon>>,
    constructors: [() => TrayIcons::new],
    methods: [fn Add(Ref<TrayIcon>) => |icons: &Rc<TrayIcons>, item: Ref<TrayIcon>| icons.add(item)],
});

spark_markup_type!(class WindowIcon {
    namespace: "SparkUI.Controls",
    handles: [Rc<WindowIcon>, Option<Rc<WindowIcon>>],
});

/// `ItemsSourceView.Count`: the count does not fit the `int` of markup.
fn items_source_view_count(view: &Rc<ItemsSourceView>) -> Result<i32, &'static str> {
    i32::try_from(view.count()).map_err(|_| "The number of items exceeds the range of Int32.")
}

/// `ItemsSourceView.GetAt`: an index that is not the index of an item is an error.
fn items_source_view_get_at(
    view: &Rc<ItemsSourceView>,
    index: i32,
) -> Result<Option<BoxedValue>, &'static str> {
    match usize::try_from(index) {
        Ok(index) if index < view.count() => Ok(view.get_at(index)),
        _ => Err("Index was out of range. Must be non-negative and less than the size of the collection."),
    }
}

/// `ItemsSourceView.KeyFromIndex`: a source without unique keys, or an index that is not the
/// index of an item, is an error.
fn items_source_view_key_from_index(
    view: &Rc<ItemsSourceView>,
    index: i32,
) -> Result<String, &'static str> {
    if !view.has_key_index_mapping() {
        return Err("The items source does not implement IKeyIndexMapping.");
    }
    match usize::try_from(index) {
        Ok(item) if item < view.count() => Ok(view.key_from_index(index)),
        _ => Err("Argument index is invalid."),
    }
}

/// `ItemsSourceView.IndexFromKey`: a source without unique keys is an error.
fn items_source_view_index_from_key(
    view: &Rc<ItemsSourceView>,
    key: String,
) -> Result<i32, &'static str> {
    if !view.has_key_index_mapping() {
        return Err("The items source does not implement IKeyIndexMapping.");
    }
    Ok(view.index_from_key(&key))
}

// The view of an items source: upstream's public members, with the public constructor and the
// unique keys of WinUI's `ItemsSourceView` (DEVIATIONS.md, Items sources). A view is an
// enumerable itself, so it is assignable to an items source.
spark_markup_type!(class ItemsSourceView {
    namespace: "SparkUI.Controls",
    handles: [Rc<ItemsSourceView>, Option<Rc<ItemsSourceView>>],
    this: Rc<ItemsSourceView>,
    interfaces: [crate::ItemsSource],
    constructors: [(crate::ItemsSource) => ItemsSourceView::new],
    properties: [
        Count: i32 { try_get: items_source_view_count },
        HasKeyIndexMapping: bool { get: |view: &Rc<ItemsSourceView>| view.has_key_index_mapping() },
    ],
    methods: [
        try fn GetAt(i32) -> Option<BoxedValue> => items_source_view_get_at,
        fn IndexOf(Option<BoxedValue>) -> i32 => |view: &Rc<ItemsSourceView>, item: Option<BoxedValue>| view.index_of(&item),
        try fn KeyFromIndex(i32) -> String => items_source_view_key_from_index,
        try fn IndexFromKey(String) -> i32 => items_source_view_index_from_key,
    ],
});

// SparkUI.Controls.Notifications

/// The setter of `Notification.Expiration`: a negative time span is an error, as a negative
/// delay is upstream when the notification is shown.
fn set_notification_expiration(
    notification: &Rc<crate::notifications::Notification>,
    value: SignedDuration,
) -> Result<(), &'static str> {
    match value.to_duration() {
        Some(expiration) => Ok(notification.set_expiration(expiration)),
        None => Err("The expiration of a notification cannot be negative."),
    }
}

// A notification created in markup (`<Notification Title=".." Message=".."/>`, the content of
// an action that shows it). `OnClick` and `OnClose` are actions, which markup cannot state, and
// are not declared.
spark_markup_type!(class crate::notifications::Notification as "Notification" {
    namespace: "SparkUI.Controls.Notifications",
    handles: [
        crate::notifications::Notification,
        Rc<crate::notifications::Notification>,
        Option<Rc<crate::notifications::Notification>>
    ],
    this: Rc<crate::notifications::Notification>,
    interfaces: [Rc<dyn crate::notifications::INotification>],
    constructors: [() => crate::notifications::Notification::empty],
    properties: [
        Title: Option<String> {
            get: |n: &Rc<crate::notifications::Notification>| n.title(),
            set: |n: &Rc<crate::notifications::Notification>, value: Option<String>| n.set_title(value)
        },
        Message: Option<String> {
            get: |n: &Rc<crate::notifications::Notification>| n.message(),
            set: |n: &Rc<crate::notifications::Notification>, value: Option<String>| n.set_message(value)
        },
        Type: crate::notifications::NotificationType {
            get: |n: &Rc<crate::notifications::Notification>| n.type_(),
            set: |n: &Rc<crate::notifications::Notification>, value: crate::notifications::NotificationType| n.set_type(value)
        },
        Expiration: SignedDuration {
            get: |n: &Rc<crate::notifications::Notification>| SignedDuration::from(n.expiration()),
            try_set: set_notification_expiration
        },
    ],
    notify_property_changed: crate::notifications::Notification,
});

// SparkUI.Controls.Documents

spark_markup_type!(class InlineCollection {
    namespace: "SparkUI.Controls.Documents",
    handles: [InlineCollection, Option<InlineCollection>],
    base: SparkList<Ref<Inline>>,
    constructors: [() => InlineCollection::new],
    methods: [
        fn Add(Ref<Inline>) => |inlines: &InlineCollection, inline: Ref<Inline>| inlines.add(inline),
        fn Add(String) => |inlines: &InlineCollection, text: String| inlines.add_text(&text),
        fn Add(Ref<Control>) => |inlines: &InlineCollection, control: Ref<Control>| inlines.add_control(control),
    ],
    attributes: [WhitespaceSignificantCollection],
});

// SparkUI.Controls.Templates

spark_markup_type!(class DataTemplates {
    namespace: "SparkUI.Controls.Templates",
    handles: [DataTemplates, Option<DataTemplates>],
    base: SparkList<Rc<dyn IDataTemplate>>,
    constructors: [() => DataTemplates::new],
    methods: [
        // A typed template without a data type is an error, as in the managed original.
        try fn Add(Rc<dyn IDataTemplate>) => |templates: &DataTemplates, item: Rc<dyn IDataTemplate>| {
            if item.as_typed_data_template().is_some_and(|typed| typed.data_type().is_none()) {
                return Err(
                    "DataTemplate inside of DataTemplates must have a DataType set. Set DataType property or use \
                     ItemTemplate with single template instead.",
                );
            }
            Ok(templates.add(item))
        },
    ],
});

// SparkUI.Controls.Primitives.PopupPositioning

// The parameters of a custom placement as a method named in markup receives them: one shared
// object, which the method changes (the record of the managed original is a reference type).
spark_markup_type!(class CustomPopupPlacement {
    namespace: "SparkUI.Controls.Primitives.PopupPositioning",
    handles: [Rc<RefCell<CustomPopupPlacement>>, Option<Rc<RefCell<CustomPopupPlacement>>>],
    this: Rc<RefCell<CustomPopupPlacement>>,
    properties: [
        PopupSize: Size { get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().popup_size() },
        Deflate: Thickness { get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().deflate() },
        Target: Ref<Visual> { get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().target() },
        AnchorRectangle: Rect {
            get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().anchor_rectangle,
            set: |placement: &Rc<RefCell<CustomPopupPlacement>>, value: Rect| placement.borrow_mut().anchor_rectangle = value
        },
        Anchor: PopupAnchor {
            get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().anchor(),
            set: |placement: &Rc<RefCell<CustomPopupPlacement>>, value: PopupAnchor| placement.borrow_mut().set_anchor(value)
        },
        Gravity: PopupGravity {
            get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().gravity(),
            set: |placement: &Rc<RefCell<CustomPopupPlacement>>, value: PopupGravity| placement.borrow_mut().set_gravity(value)
        },
        ConstraintAdjustment: PopupPositionerConstraintAdjustment {
            get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().constraint_adjustment,
            set: |placement: &Rc<RefCell<CustomPopupPlacement>>, value: PopupPositionerConstraintAdjustment| {
                placement.borrow_mut().constraint_adjustment = value
            }
        },
        Offset: Point {
            get: |placement: &Rc<RefCell<CustomPopupPlacement>>| placement.borrow().offset,
            set: |placement: &Rc<RefCell<CustomPopupPlacement>>, value: Point| placement.borrow_mut().offset = value
        },
    ],
});

// The delegate type of the `CustomPopupPlacementCallback` properties: a delegate with one
// `Invoke` method, so that markup accepts the name of a method of the root object with that
// signature as the value of such a property.
spark_markup_type!(class CustomPopupPlacementCallbackValue as "CustomPopupPlacementCallback" {
    namespace: "SparkUI.Controls.Primitives.PopupPositioning",
    handles: [CustomPopupPlacementCallbackValue, Option<CustomPopupPlacementCallbackValue>],
    base: MarkupDelegate,
    methods: [
        fn Invoke(Rc<RefCell<CustomPopupPlacement>>) =>
            |callback: &CustomPopupPlacementCallbackValue, placement: Rc<RefCell<CustomPopupPlacement>>| {
                (callback.0)(&mut placement.borrow_mut())
            },
    ],
});

/// The callback that calls a method named in markup: the method receives the parameters as
/// one shared object, and what it leaves in them is the placement.
fn custom_popup_placement_callback(method: &MarkupDelegate) -> CustomPopupPlacementCallbackValue {
    let method = method.clone();
    CustomPopupPlacementCallbackValue(Rc::new(move |placement: &mut CustomPopupPlacement| {
        let shared = Rc::new(RefCell::new(placement.clone()));
        method.invoke(&[Some(Rc::new(shared.clone()) as BoxedValue)]);
        *placement = shared.borrow().clone();
    }))
}

// SparkUI.Collections

/// Carries the metadata of the notifying list of items of this crate (the
/// list type belongs to the base crate).
#[doc(hidden)]
pub struct SparkListOf<T>(std::marker::PhantomData<T>);

// The lists the named collections of this crate derive from.

spark_markup_type!(class SparkListOf<Ref<Control>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<Control>>, Option<SparkList<Ref<Control>>>],
    this: SparkList<Ref<Control>>,
    generic: "SparkList`1" [Ref<Control>],
    constructors: [() => SparkList::<Ref<Control>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<Control>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<Control>) => |list: &SparkList<Ref<Control>>, item: Ref<Control>| list.add(item)],
});

spark_markup_type!(class SparkListOf<Ref<Inline>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<Inline>>, Option<SparkList<Ref<Inline>>>],
    this: SparkList<Ref<Inline>>,
    generic: "SparkList`1" [Ref<Inline>],
    constructors: [() => SparkList::<Ref<Inline>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<Inline>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<Inline>) => |list: &SparkList<Ref<Inline>>, item: Ref<Inline>| list.add(item)],
});

spark_markup_type!(class SparkListOf<Rc<dyn IDataTemplate>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Rc<dyn IDataTemplate>>, Option<SparkList<Rc<dyn IDataTemplate>>>],
    this: SparkList<Rc<dyn IDataTemplate>>,
    generic: "SparkList`1" [Rc<dyn IDataTemplate>],
    constructors: [() => SparkList::<Rc<dyn IDataTemplate>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Rc<dyn IDataTemplate>>| list.count() as i32 },
    ],
    methods: [fn Add(Rc<dyn IDataTemplate>) => |list: &SparkList<Rc<dyn IDataTemplate>>, item: Rc<dyn IDataTemplate>| list.add(item)],
});

spark_markup_type!(class SparkListOf<Ref<RowDefinition>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<RowDefinition>>, Option<SparkList<Ref<RowDefinition>>>],
    this: SparkList<Ref<RowDefinition>>,
    generic: "SparkList`1" [Ref<RowDefinition>],
    constructors: [() => SparkList::<Ref<RowDefinition>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<RowDefinition>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<RowDefinition>) => |list: &SparkList<Ref<RowDefinition>>, item: Ref<RowDefinition>| list.add(item)],
});

spark_markup_type!(class SparkListOf<Ref<ColumnDefinition>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<ColumnDefinition>>, Option<SparkList<Ref<ColumnDefinition>>>],
    this: SparkList<Ref<ColumnDefinition>>,
    generic: "SparkList`1" [Ref<ColumnDefinition>],
    constructors: [() => SparkList::<Ref<ColumnDefinition>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<ColumnDefinition>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<ColumnDefinition>) => |list: &SparkList<Ref<ColumnDefinition>>, item: Ref<ColumnDefinition>| list.add(item)],
});

spark_markup_type!(class SparkListOf<Ref<TrayIcon>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<TrayIcon>>, Option<SparkList<Ref<TrayIcon>>>],
    this: SparkList<Ref<TrayIcon>>,
    generic: "SparkList`1" [Ref<TrayIcon>],
    constructors: [() => SparkList::<Ref<TrayIcon>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<TrayIcon>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<TrayIcon>) => |list: &SparkList<Ref<TrayIcon>>, item: Ref<TrayIcon>| list.add(item)],
});

// The commands of a command bar.
spark_markup_type!(interface dyn crate::ICommandBarElement as "ICommandBarElement" {
    namespace: "SparkUI.Controls",
    handles: [Rc<dyn crate::ICommandBarElement>, Option<Rc<dyn crate::ICommandBarElement>>],
});

spark_markup_type!(class SparkListOf<Rc<dyn crate::ICommandBarElement>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Rc<dyn crate::ICommandBarElement>>, Option<SparkList<Rc<dyn crate::ICommandBarElement>>>],
    this: SparkList<Rc<dyn crate::ICommandBarElement>>,
    generic: "SparkList`1" [Rc<dyn crate::ICommandBarElement>],
    constructors: [() => SparkList::<Rc<dyn crate::ICommandBarElement>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Rc<dyn crate::ICommandBarElement>>| list.count() as i32 },
    ],
    methods: [
        fn Add(Rc<dyn crate::ICommandBarElement>) =>
            |list: &SparkList<Rc<dyn crate::ICommandBarElement>>, item: Rc<dyn crate::ICommandBarElement>| list.add(item),
    ],
});

// The items of a native menu.
spark_markup_type!(class SparkListOf<Ref<NativeMenuItemBase>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<NativeMenuItemBase>>, Option<SparkList<Ref<NativeMenuItemBase>>>],
    this: SparkList<Ref<NativeMenuItemBase>>,
    generic: "SparkList`1" [Ref<NativeMenuItemBase>],
    constructors: [() => SparkList::<Ref<NativeMenuItemBase>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<NativeMenuItemBase>>| list.count() as i32 },
    ],
    methods: [
        fn Add(Ref<NativeMenuItemBase>) =>
            |list: &SparkList<Ref<NativeMenuItemBase>>, item: Ref<NativeMenuItemBase>| list.add(item),
    ],
});

// The pages of a multi page (`MultiPage.Pages`).
spark_markup_type!(class SparkListOf<Ref<Page>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<Page>>, Option<SparkList<Ref<Page>>>],
    this: SparkList<Ref<Page>>,
    generic: "SparkList`1" [Ref<Page>],
    constructors: [() => SparkList::<Ref<Page>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<Page>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<Page>) => |list: &SparkList<Ref<Page>>, item: Ref<Page>| list.add(item)],
});

// The columns of a table view (`TableView.Columns`).
spark_markup_type!(class SparkListOf<Ref<TableViewColumn>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<TableViewColumn>>, Option<SparkList<Ref<TableViewColumn>>>],
    this: SparkList<Ref<TableViewColumn>>,
    generic: "SparkList`1" [Ref<TableViewColumn>],
    constructors: [() => SparkList::<Ref<TableViewColumn>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<TableViewColumn>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<TableViewColumn>) => |list: &SparkList<Ref<TableViewColumn>>, item: Ref<TableViewColumn>| list.add(item)],
});

// The visual state groups of an element (`VisualStateManager.VisualStateGroups`).
spark_markup_type!(class SparkListOf<Ref<VisualStateGroup>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<VisualStateGroup>>, Option<SparkList<Ref<VisualStateGroup>>>],
    this: SparkList<Ref<VisualStateGroup>>,
    generic: "SparkList`1" [Ref<VisualStateGroup>],
    constructors: [() => SparkList::<Ref<VisualStateGroup>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<VisualStateGroup>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<VisualStateGroup>) => |list: &SparkList<Ref<VisualStateGroup>>, item: Ref<VisualStateGroup>| list.add(item)],
});

// The states of a visual state group (`VisualStateGroup.States`).
spark_markup_type!(class SparkListOf<Ref<VisualState>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<VisualState>>, Option<SparkList<Ref<VisualState>>>],
    this: SparkList<Ref<VisualState>>,
    generic: "SparkList`1" [Ref<VisualState>],
    constructors: [() => SparkList::<Ref<VisualState>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<VisualState>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<VisualState>) => |list: &SparkList<Ref<VisualState>>, item: Ref<VisualState>| list.add(item)],
});

// The items of a swipe control side (`SwipeItems`).
spark_markup_type!(class SparkListOf<Ref<SwipeItem>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<SwipeItem>>, Option<SparkList<Ref<SwipeItem>>>],
    this: SparkList<Ref<SwipeItem>>,
    generic: "SparkList`1" [Ref<SwipeItem>],
    constructors: [() => SparkList::<Ref<SwipeItem>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<SwipeItem>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<SwipeItem>) => |list: &SparkList<Ref<SwipeItem>>, item: Ref<SwipeItem>| list.add(item)],
});

// The triggers of a visual state (`VisualState.StateTriggers`).
spark_markup_type!(class SparkListOf<Ref<StateTriggerBase>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<StateTriggerBase>>, Option<SparkList<Ref<StateTriggerBase>>>],
    this: SparkList<Ref<StateTriggerBase>>,
    generic: "SparkList`1" [Ref<StateTriggerBase>],
    constructors: [() => SparkList::<Ref<StateTriggerBase>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<StateTriggerBase>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<StateTriggerBase>) => |list: &SparkList<Ref<StateTriggerBase>>, item: Ref<StateTriggerBase>| list.add(item)],
});

// The transitions of a visual state group (`VisualStateGroup.Transitions`).
spark_markup_type!(class SparkListOf<Ref<VisualTransition>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<VisualTransition>>, Option<SparkList<Ref<VisualTransition>>>],
    this: SparkList<Ref<VisualTransition>>,
    generic: "SparkList`1" [Ref<VisualTransition>],
    constructors: [() => SparkList::<Ref<VisualTransition>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<VisualTransition>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<VisualTransition>) => |list: &SparkList<Ref<VisualTransition>>, item: Ref<VisualTransition>| list.add(item)],
});

// The timelines of a storyboard (`Storyboard.Children`).
spark_markup_type!(class SparkListOf<Ref<Timeline>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<Timeline>>, Option<SparkList<Ref<Timeline>>>],
    this: SparkList<Ref<Timeline>>,
    generic: "SparkList`1" [Ref<Timeline>],
    constructors: [() => SparkList::<Ref<Timeline>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<Timeline>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<Timeline>) => |list: &SparkList<Ref<Timeline>>, item: Ref<Timeline>| list.add(item)],
});

// The key frames of a `DoubleAnimationUsingKeyFrames`.
spark_markup_type!(class SparkListOf<Ref<DoubleKeyFrame>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<DoubleKeyFrame>>, Option<SparkList<Ref<DoubleKeyFrame>>>],
    this: SparkList<Ref<DoubleKeyFrame>>,
    generic: "SparkList`1" [Ref<DoubleKeyFrame>],
    constructors: [() => SparkList::<Ref<DoubleKeyFrame>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<DoubleKeyFrame>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<DoubleKeyFrame>) => |list: &SparkList<Ref<DoubleKeyFrame>>, item: Ref<DoubleKeyFrame>| list.add(item)],
});

// The key frames of a `ColorAnimationUsingKeyFrames`.
spark_markup_type!(class SparkListOf<Ref<ColorKeyFrame>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<ColorKeyFrame>>, Option<SparkList<Ref<ColorKeyFrame>>>],
    this: SparkList<Ref<ColorKeyFrame>>,
    generic: "SparkList`1" [Ref<ColorKeyFrame>],
    constructors: [() => SparkList::<Ref<ColorKeyFrame>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<ColorKeyFrame>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<ColorKeyFrame>) => |list: &SparkList<Ref<ColorKeyFrame>>, item: Ref<ColorKeyFrame>| list.add(item)],
});

// The key frames of a `PointAnimationUsingKeyFrames`.
spark_markup_type!(class SparkListOf<Ref<PointKeyFrame>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<PointKeyFrame>>, Option<SparkList<Ref<PointKeyFrame>>>],
    this: SparkList<Ref<PointKeyFrame>>,
    generic: "SparkList`1" [Ref<PointKeyFrame>],
    constructors: [() => SparkList::<Ref<PointKeyFrame>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<PointKeyFrame>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<PointKeyFrame>) => |list: &SparkList<Ref<PointKeyFrame>>, item: Ref<PointKeyFrame>| list.add(item)],
});

// The key frames of an `ObjectAnimationUsingKeyFrames`.
spark_markup_type!(class SparkListOf<Ref<ObjectKeyFrame>> as "SparkList`1" {
    namespace: "SparkUI.Collections",
    handles: [SparkList<Ref<ObjectKeyFrame>>, Option<SparkList<Ref<ObjectKeyFrame>>>],
    this: SparkList<Ref<ObjectKeyFrame>>,
    generic: "SparkList`1" [Ref<ObjectKeyFrame>],
    constructors: [() => SparkList::<Ref<ObjectKeyFrame>>::new],
    properties: [
        Capacity: i32 { get: list_capacity, try_set: set_list_capacity },
        Count: i32 { get: |list: &SparkList<Ref<ObjectKeyFrame>>| list.count() as i32 },
    ],
    methods: [fn Add(Ref<ObjectKeyFrame>) => |list: &SparkList<Ref<ObjectKeyFrame>>, item: Ref<ObjectKeyFrame>| list.add(item)],
});

// The arguments of `ScrollViewer.ScrollChanged` and the type of its routed event. `classes.rs`
// declares the arguments of the routed events of the classes whose `markup:` part it generates;
// the scroll viewer declares its part in its own file (with its public methods), so the two
// declarations its event needs are written here.

spark_markup_type!(class RoutedEventOf<ScrollChangedEventArgs> as "RoutedEvent`1" {
    namespace: "SparkUI.Interactivity",
    handles: [RoutedEvent<ScrollChangedEventArgs>, Option<RoutedEvent<ScrollChangedEventArgs>>],
    base: RoutedEvent,
    generic: "RoutedEvent`1" [ScrollChangedEventArgs],
});

/// The arguments of a routed event as the arguments of `ScrollChanged`.
fn scroll_changed_event_args<R>(
    e: &Rc<dyn IRoutedEventArgs>,
    f: impl FnOnce(&ScrollChangedEventArgs) -> R,
) -> Result<R, String> {
    match e
        .query_args(std::any::TypeId::of::<ScrollChangedEventArgs>())
        .and_then(|args| args.downcast_ref::<ScrollChangedEventArgs>())
    {
        Some(args) => Ok(f(args)),
        None => Err(format!(
            "The arguments are not {}.",
            std::any::type_name::<ScrollChangedEventArgs>()
        )),
    }
}

spark_markup_type!(class ScrollChangedEventArgs {
    namespace: "SparkUI.Controls",
    handles: [ScrollChangedEventArgs],
    this: Rc<dyn IRoutedEventArgs>,
    base: Rc<dyn IRoutedEventArgs>,
    properties: [
        ExtentDelta: Vector {
            try_get: |e: &Rc<dyn IRoutedEventArgs>| scroll_changed_event_args(e, |e| e.extent_delta())
        },
        OffsetDelta: Vector {
            try_get: |e: &Rc<dyn IRoutedEventArgs>| scroll_changed_event_args(e, |e| e.offset_delta())
        },
        ViewportDelta: Vector {
            try_get: |e: &Rc<dyn IRoutedEventArgs>| scroll_changed_event_args(e, |e| e.viewport_delta())
        },
    ],
});

/// The types declared in this file.
pub(super) const TYPES: &[&MarkupType] = &[
    <crate::notifications::Notification as MarkupTyped>::MARKUP,
    <RoutedEventOf<ScrollChangedEventArgs> as MarkupTyped>::MARKUP,
    <ScrollChangedEventArgs as MarkupTyped>::MARKUP,
    <dyn crate::ICommandBarElement as MarkupTyped>::MARKUP,
    <SparkListOf<Rc<dyn crate::ICommandBarElement>> as MarkupTyped>::MARKUP,
    <Controls as MarkupTyped>::MARKUP,
    <RowDefinitions as MarkupTyped>::MARKUP,
    <ColumnDefinitions as MarkupTyped>::MARKUP,
    <ItemCollection as MarkupTyped>::MARKUP,
    <TrayIcons as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<TrayIcon>> as MarkupTyped>::MARKUP,
    <WindowIcon as MarkupTyped>::MARKUP,
    <ItemsSourceView as MarkupTyped>::MARKUP,
    <InlineCollection as MarkupTyped>::MARKUP,
    <DataTemplates as MarkupTyped>::MARKUP,
    <CustomPopupPlacement as MarkupTyped>::MARKUP,
    <CustomPopupPlacementCallbackValue as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<Control>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<Inline>> as MarkupTyped>::MARKUP,
    <SparkListOf<Rc<dyn IDataTemplate>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<RowDefinition>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<ColumnDefinition>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<NativeMenuItemBase>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<Page>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<TableViewColumn>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<VisualStateGroup>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<VisualState>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<StateTriggerBase>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<SwipeItem>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<VisualTransition>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<Timeline>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<DoubleKeyFrame>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<ColorKeyFrame>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<PointKeyFrame>> as MarkupTyped>::MARKUP,
    <SparkListOf<Ref<ObjectKeyFrame>> as MarkupTyped>::MARKUP,
];

/// Registers what the untyped value conversions need of the types of this file that
/// no first use shows: the nullable forms and the casts of the types that members of
/// markup types hold (compiled markup converts a value for such a member before it
/// sets it, and setting it registers nothing). Every other type registers when it is
/// first used ([`ValueTypeRegistration`](spark_ui_base::data::core::ValueTypeRegistration)).
pub(super) fn register_value_types() {
    ValueTypes::register_cast::<RoutedEvent<ScrollChangedEventArgs>, RoutedEvent>(|event| {
        event.as_routed_event()
    });
    ValueTypes::register_nullable::<SparkList<Rc<dyn crate::ICommandBarElement>>>();
    ValueTypes::register_nullable::<SparkList<Ref<Control>>>();
    ValueTypes::register_nullable::<SparkList<Ref<Inline>>>();
    ValueTypes::register_nullable::<SparkList<Rc<dyn IDataTemplate>>>();
    ValueTypes::register_nullable::<SparkList<Ref<RowDefinition>>>();
    ValueTypes::register_nullable::<SparkList<Ref<ColumnDefinition>>>();
    ValueTypes::register_nullable::<SparkList<Ref<NativeMenuItemBase>>>();
    ValueTypes::register_nullable::<SparkList<Ref<Page>>>();
    ValueTypes::register_nullable::<SparkList<Ref<TableViewColumn>>>();
    ValueTypes::register_nullable::<SparkList<Ref<VisualStateGroup>>>();
    ValueTypes::register_nullable::<SparkList<Ref<VisualState>>>();
    ValueTypes::register_nullable::<SparkList<Ref<StateTriggerBase>>>();
    ValueTypes::register_nullable::<SparkList<Ref<SwipeItem>>>();
    ValueTypes::register_nullable::<SparkList<Ref<VisualTransition>>>();
    ValueTypes::register_nullable::<SparkList<Ref<Timeline>>>();
    ValueTypes::register_nullable::<SparkList<Ref<DoubleKeyFrame>>>();
    ValueTypes::register_nullable::<SparkList<Ref<ColorKeyFrame>>>();
    ValueTypes::register_nullable::<SparkList<Ref<PointKeyFrame>>>();
    ValueTypes::register_nullable::<SparkList<Ref<ObjectKeyFrame>>>();
    ValueTypes::register_nullable::<Rc<RefCell<CustomPopupPlacement>>>();
    // A named collection is the list it derives from: the same list, so that the members
    // of the list (`Capacity`) are reached through the collection.
    // The collection handles of items controls: a property that holds one takes the handle
    // (and null) from an untyped value, and a binding delivers a handle to it.
    ValueTypes::register_nullable::<crate::ItemsSource>();
    // A notification is a reference type, boxed as itself, and a notification of the contract.
    crate::notifications::Notification::ensure_registered();
    crate::ItemsSource::register_binding_conversion::<crate::ItemsSource>();
    // The selected items of a selecting control are a list (upstream `IList`), so an
    // enumerable: the handle shares the list, and a binding delivers it to an items source
    // (`{Binding #list.SelectedItems}` as the items of an action).
    ValueTypes::register_cast::<crate::primitives::SelectedItemsList, crate::ItemsSource>(|list| {
        crate::ItemsSource::from(list.0.clone())
    });
    ValueTypes::register_conversion::<
        crate::primitives::SelectedItemsList,
        Option<crate::ItemsSource>,
    >(|list| Some(Some(crate::ItemsSource::from(list.0.clone()))));
    // A font collection is a read-only list of font families (`IReadOnlyList<FontFamily>` in
    // the managed original), which a binding delivers to an items source
    // (`{Binding SystemFonts, Source={x:Static FontManager.Current}}`): the items are the
    // font families of the collection.
    crate::ItemsSource::register_binding_conversion_with::<
        Rc<dyn spark_ui_base::media::fonts::IFontCollection>,
    >(|fonts| crate::ItemsSource::from_values(fonts.font_families()));
    // A list of untyped items is an enumerable (a list of the runtime library the run-time
    // loader creates for markup, `List<T>` or `ArrayList`): the handle shares the list.
    ValueTypes::register_cast::<Rc<SparkList<Option<BoxedValue>>>, crate::ItemsSource>(|list| {
        crate::ItemsSource::from(list.clone())
    });
    // A vector of untyped values is an enumerable too (the errors of a control, an
    // `IEnumerable<object>` in the managed original, which the template of the errors binds
    // to the items of an items control): the handle holds the items of the vector. The
    // conversions are what a binding delivers the vector with, to the handle and to its
    // nullable form.
    ValueTypes::register_cast::<Vec<BoxedValue>, crate::ItemsSource>(|items| {
        crate::ItemsSource::from(items.clone())
    });
    ValueTypes::register_conversion::<Vec<BoxedValue>, Option<crate::ItemsSource>>(|items| {
        Some(Some(crate::ItemsSource::from(items.clone())))
    });
    ValueTypes::register_cast::<Vec<Option<BoxedValue>>, crate::ItemsSource>(|items| {
        crate::ItemsSource::from(items.clone())
    });
    ValueTypes::register_conversion::<Vec<Option<BoxedValue>>, Option<crate::ItemsSource>>(
        |items| Some(Some(crate::ItemsSource::from(items.clone()))),
    );
    // A view of an items source is an enumerable too (upstream `ItemsSourceView :
    // IReadOnlyList<object?>`): the handle is the view itself, which an items control then
    // reads through (`ItemsSourceView::get_or_create` returns it as it is).
    ValueTypes::register_nullable::<Rc<ItemsSourceView>>();
    ValueTypes::register_cast::<Rc<ItemsSourceView>, crate::ItemsSource>(|view| {
        crate::ItemsSource::from(view.clone())
    });
    ValueTypes::register_conversion::<Rc<ItemsSourceView>, Option<crate::ItemsSource>>(|view| {
        Some(Some(crate::ItemsSource::from(view.clone())))
    });
    ValueTypes::register_nullable::<SparkList<Ref<TrayIcon>>>();
}

/// Registers every type of this file that registers when it is first used: what the
/// tables of types (`type-tables`) register at start-up.
pub(super) fn register_value_type_table() {
    ValueTypes::register_used::<dyn crate::ICommandBarElement>();
    ValueTypes::register_used::<Controls>();
    ValueTypes::register_used::<RowDefinitions>();
    ValueTypes::register_used::<ColumnDefinitions>();
    ValueTypes::register_used::<ItemCollection>();
    ValueTypes::register_used::<InlineCollection>();
    ValueTypes::register_used::<DataTemplates>();
    ValueTypes::register_used::<WindowIcon>();
    ValueTypes::register_used::<CustomPopupPlacementCallbackValue>();
    ValueTypes::register_used::<crate::primitives::SelectedItemsList>();
    ValueTypes::register_used::<TrayIcons>();
}

impl spark_ui_base::data::core::ValueTypeRegistration for dyn crate::ICommandBarElement {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<Rc<dyn crate::ICommandBarElement>>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for Controls {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<Controls>();
        ValueTypes::register_cast::<Controls, SparkList<Ref<Control>>>(|c| (**c).clone());
        // The named collections whose Rust type dereferences to the list: generated code
        // passes a reference to such a collection where a member of the list takes the list.
        ValueTypes::register_deref::<Controls, SparkList<Ref<Control>>>(|c| c);
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for RowDefinitions {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<RowDefinitions>();
        ValueTypes::register_cast::<RowDefinitions, SparkList<Ref<RowDefinition>>>(|c| {
            (***c).clone()
        });
        ValueTypes::register_deref::<RowDefinitions, SparkList<Ref<RowDefinition>>>(|c| c);
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for ColumnDefinitions {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<ColumnDefinitions>();
        ValueTypes::register_cast::<ColumnDefinitions, SparkList<Ref<ColumnDefinition>>>(|c| {
            (***c).clone()
        });
        ValueTypes::register_deref::<ColumnDefinitions, SparkList<Ref<ColumnDefinition>>>(|c| c);
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for ItemCollection {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<ItemCollection>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for InlineCollection {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<InlineCollection>();
        ValueTypes::register_cast::<InlineCollection, SparkList<Ref<Inline>>>(|c| (**c).clone());
        ValueTypes::register_deref::<InlineCollection, SparkList<Ref<Inline>>>(|c| c);
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for DataTemplates {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<DataTemplates>();
        ValueTypes::register_cast::<DataTemplates, SparkList<Rc<dyn IDataTemplate>>>(|c| {
            (**c).clone()
        });
        ValueTypes::register_deref::<DataTemplates, SparkList<Rc<dyn IDataTemplate>>>(|c| c);
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for WindowIcon {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<Rc<WindowIcon>>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for CustomPopupPlacementCallbackValue {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<CustomPopupPlacementCallbackValue>();
        // The delegate of a method named in markup is a callback: the value of a
        // `CustomPopupPlacementCallback` property.
        ValueTypes::register_cast::<MarkupDelegate, CustomPopupPlacementCallbackValue>(
            custom_popup_placement_callback,
        );
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::primitives::SelectedItemsList {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::primitives::SelectedItemsList>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for TrayIcons {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<Rc<TrayIcons>>();
        ValueTypes::register_cast::<Rc<TrayIcons>, SparkList<Ref<TrayIcon>>>(|c| (***c).clone());
    }
}
