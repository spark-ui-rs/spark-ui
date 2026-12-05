use crate::NativeMenu;
use spark_ui_base::{
    spark_class, spark_class_info, spark_impl_classes, spark_properties, DirectProperty, Ref,
    SparkObject, SparkObjectImpl, SparkProperty, WeakRef,
};
use std::cell::RefCell;

/// The base class of the items of a [`NativeMenu`].
#[repr(C)]
pub struct NativeMenuItemBase {
    base: SparkObject,
    /// The menu that holds the item. A back pointer: the menu owns its
    /// items.
    parent: RefCell<Option<WeakRef<NativeMenu>>>,
}

spark_class!(NativeMenuItemBase: SparkObject);
spark_class_info!(NativeMenuItemBase {});
spark_impl_classes!(NativeMenuItemBase: SparkObjectImpl);

spark_properties! {
    impl NativeMenuItemBase {
        /// Defines the `Parent` property.
        pub fn parent_property() -> DirectProperty<NativeMenuItemBase, Option<Ref<NativeMenu>>> {
            SparkProperty::register_direct::<NativeMenuItemBase, _>("Parent", |o| o.parent(), None, None)
        }
    }
}

impl NativeMenuItemBase {
    /// Creates the class data; see [`SparkObject::construct`]. For the
    /// classes of this crate that derive from this one.
    pub(crate) fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
            parent: RefCell::new(None),
        }
    }

    /// The menu that holds the item.
    pub fn parent(&self) -> Option<Ref<NativeMenu>> {
        let parent = self.parent.borrow().clone();
        parent.and_then(|parent| parent.upgrade())
    }

    pub(crate) fn set_parent(&self, value: Option<Ref<NativeMenu>>) {
        let old = self.parent();
        if old == value {
            return;
        }
        *self.parent.borrow_mut() = value.as_ref().map(|value| value.downgrade());
        self.raise_direct_property_changed(Self::parent_property(), &old, &value);
    }
}
