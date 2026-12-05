// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    data::{converters::IValueConverter, core::ValueType, BindingError},
    utilities::CultureInfo,
    BoxedValue, SparkProperty,
};
use spark_ui_controls::SplitViewPanePlacement as NativeType;
use sparkdock_model::core::SplitViewPanePlacement as ModelType;
use std::rc::Rc;
/// Original SplitViewPanePlacementConverter preserving unrelated input object identity.
pub struct SplitViewPanePlacementConverter;
impl PartialEq for SplitViewPanePlacementConverter {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl SplitViewPanePlacementConverter {
    /// Creates the source converter.
    pub fn new() -> Rc<Self> {
        Rc::new(Self)
    }
    /// Gets the source shared instance on the UI thread.
    pub fn instance() -> Rc<Self> {
        spark_ui_base::spark_thread_local! {static INSTANCE:Rc<SplitViewPanePlacementConverter>=SplitViewPanePlacementConverter::new();}
        INSTANCE.with(Rc::clone)
    }
}
impl IValueConverter for SplitViewPanePlacementConverter {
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
        let result: BoxedValue = match model {
            ModelType::Left => Rc::new(NativeType::Left),
            ModelType::Right => Rc::new(NativeType::Right),
            ModelType::Top => Rc::new(NativeType::Top),
            ModelType::Bottom => Rc::new(NativeType::Bottom),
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
            NativeType::Right => Rc::new(ModelType::Right),
            NativeType::Top => Rc::new(ModelType::Top),
            NativeType::Bottom => Rc::new(ModelType::Bottom),
        };
        Ok(Some(result))
    }
}
spark_ui_base::spark_markup_type!(class SplitViewPanePlacementConverter{namespace:"SparkDock.UI.Converters",this:Rc<SplitViewPanePlacementConverter>,handles:[Rc<SplitViewPanePlacementConverter>,Option<Rc<SplitViewPanePlacementConverter>>],interfaces:[Rc<dyn IValueConverter>],constructors:[()=>SplitViewPanePlacementConverter::new],fields:[Instance:Rc<SplitViewPanePlacementConverter> =>SplitViewPanePlacementConverter::instance],});
