// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
//! UI-specific model projections augment the original Core-owned contract.
use spark_ui_base::data::core::ValueTypes;
use sparkdock_model::{controls::IDocument, core::IDockable};
use std::rc::Rc;
pub(crate) fn register() {
    ValueTypes::register_boxed_cast::<Rc<dyn IDockable>, Rc<dyn IDocument>>(|v| {
        crate::model_projection::dockable(Some(v))?.as_document()
    });
}
