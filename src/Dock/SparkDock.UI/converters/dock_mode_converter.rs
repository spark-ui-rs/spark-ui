// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    data::{converters::IValueConverter, core::ValueType, BindingError},
    utilities::CultureInfo,
    BoxedValue, SparkProperty,
};
use spark_ui_controls::Dock as NativeType;
use sparkdock_model::core::DockMode as ModelType;
use std::rc::Rc;
/// Original DockModeConverter preserving unrelated input object identity.
pub struct DockModeConverter;
impl PartialEq for DockModeConverter {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl DockModeConverter {
    /// Creates the source converter.
    pub fn new() -> Rc<Self> {
        Rc::new(Self)
    }
    /// Gets the source shared instance on the UI thread.
    pub fn instance() -> Rc<Self> {
        spark_ui_base::spark_thread_local! {static INSTANCE:Rc<DockModeConverter>=DockModeConverter::new();}
        INSTANCE.with(Rc::clone)
    }
}
impl IValueConverter for DockModeConverter {
    fn convert(
        &self,
        value: Option<&BoxedValue>,
        _target: ValueType,
        _parameter: Option<&BoxedValue>,
        _culture: &CultureInfo,
    ) -> Result<Option<BoxedValue>, BindingError> {
        let Some(value) = value else {
            return Ok(Some(SparkProperty::unset_value()));
        };
        let Some(model) = value.downcast_ref::<ModelType>() else {
            return Ok(Some(value.clone()));
        };
        let result: BoxedValue = match *model {
            ModelType::Left => Rc::new(NativeType::Left),
            ModelType::Bottom => Rc::new(NativeType::Bottom),
            ModelType::Right => Rc::new(NativeType::Right),
            ModelType::Top => Rc::new(NativeType::Top),
            _ => SparkProperty::unset_value(),
        };
        Ok(Some(result))
    }
    fn convert_back(
        &self,
        value: Option<&BoxedValue>,
        _target: ValueType,
        _parameter: Option<&BoxedValue>,
        _culture: &CultureInfo,
    ) -> Result<Option<BoxedValue>, BindingError> {
        let Some(value) = value else {
            return Ok(Some(SparkProperty::unset_value()));
        };
        let Some(native) = value.downcast_ref::<NativeType>() else {
            return Ok(Some(value.clone()));
        };
        let result: BoxedValue = match native {
            NativeType::Left => Rc::new(ModelType::Left),
            NativeType::Bottom => Rc::new(ModelType::Bottom),
            NativeType::Right => Rc::new(ModelType::Right),
            NativeType::Top => Rc::new(ModelType::Top),
        };
        Ok(Some(result))
    }
}
spark_ui_base::spark_markup_type!(class DockModeConverter{namespace:"SparkDock.UI.Converters",this:Rc<DockModeConverter>,handles:[Rc<DockModeConverter>,Option<Rc<DockModeConverter>>],interfaces:[Rc<dyn IValueConverter>],constructors:[()=>DockModeConverter::new],fields:[Instance:Rc<DockModeConverter> =>DockModeConverter::instance],});
