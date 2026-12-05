//! The file of the module `placed`, named by `#[path]`. Its own modules are next to it.

use spark_ui_base::{spark_class, Control};

mod inner;

pub struct Placed {
    base: Control,
}

spark_class!(Placed: Control);
