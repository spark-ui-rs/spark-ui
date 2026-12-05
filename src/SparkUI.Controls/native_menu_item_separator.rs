use crate::NativeMenuItem;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, SparkObjectImplExt,
};

/// A separator between the items of a native menu.
#[repr(C)]
pub struct NativeMenuItemSeparator {
    base: NativeMenuItem,
}

spark_class!(NativeMenuItemSeparator: NativeMenuItem);
spark_class_info!(NativeMenuItemSeparator {
    new: NativeMenuItemSeparator::new
});

impl SparkObjectImpl for NativeMenuItemSeparator {
    fn constructed(this: &Self) {
        Self::parent_constructed(this);
        this.set_current_value(NativeMenuItem::header_property(), Some("-".to_string()));
    }
}

impl NativeMenuItemSeparator {
    pub fn new() -> Ref<Self> {
        instantiate(Self {
            base: NativeMenuItem::construct(),
        })
    }
}
