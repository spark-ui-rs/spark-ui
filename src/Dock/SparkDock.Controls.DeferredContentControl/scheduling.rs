// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::{DeferredContentPresentationSettings, DeferredContentPresentationTimeline};
use spark_ui_base::{
    spark_properties, AttachedProperty, SparkObject, SparkProperty, StyledElement,
    StyledPropertyOptions,
};
use std::rc::Rc;
use std::time::Duration;
/// Inheritable timeline scope and per-host scheduling metadata.
pub struct DeferredContentScheduling;
spark_ui_base::spark_static_type!(DeferredContentScheduling);
spark_ui_base::spark_markup_type!(static DeferredContentScheduling{type_info:DeferredContentScheduling});
spark_properties! {impl DeferredContentScheduling {
    /// Identifies the inheritable optional timeline scope.
    pub fn timeline_property()->AttachedProperty<Option<Rc<DeferredContentPresentationTimeline>>>{SparkProperty::register_attached_with::<DeferredContentScheduling,SparkObject,_>("Timeline",StyledPropertyOptions::new(None).inherits(true))}
    /// Identifies the inheritable per-host delay, initially zero.
    pub fn delay_property()->AttachedProperty<Duration>{SparkProperty::register_attached_with::<DeferredContentScheduling,SparkObject,_>("Delay",StyledPropertyOptions::new(Duration::ZERO).inherits(true))}
    /// Identifies the inheritable per-host presentation order, initially zero.
    pub fn order_property()->AttachedProperty<i32>{SparkProperty::register_attached_with::<DeferredContentScheduling,SparkObject,_>("Order",StyledPropertyOptions::new(0).inherits(true))}
}}
impl DeferredContentScheduling {
    /// Gets the optional timeline scope.
    pub fn get_timeline(target: &SparkObject) -> Option<Rc<DeferredContentPresentationTimeline>> {
        target.get_value(Self::timeline_property())
    }
    /// Sets the optional timeline scope.
    pub fn set_timeline(
        target: &SparkObject,
        value: Option<Rc<DeferredContentPresentationTimeline>>,
    ) {
        target.set_value(Self::timeline_property(), value);
    }
    /// Gets the inherited or local delay.
    pub fn get_delay(target: &SparkObject) -> Duration {
        target.get_value(Self::delay_property())
    }
    /// Sets the inherited delay.
    pub fn set_delay(target: &SparkObject, value: Duration) {
        target.set_value(Self::delay_property(), value);
    }
    /// Gets the inherited or local presentation order.
    pub fn get_order(target: &SparkObject) -> i32 {
        target.get_value(Self::order_property())
    }
    /// Sets the inherited presentation order.
    pub fn set_order(target: &SparkObject, value: i32) {
        target.set_value(Self::order_property(), value);
    }
}
pub(crate) fn resolve_timeline(target: &SparkObject) -> Rc<DeferredContentPresentationTimeline> {
    if let Some(timeline) = DeferredContentScheduling::get_timeline(target) {
        return timeline;
    }
    if !target.is_set(DeferredContentScheduling::timeline_property()) {
        if let Some(parent) = target
            .to_ref()
            .cast::<StyledElement>()
            .and_then(|s| s.templated_parent())
        {
            return resolve_timeline(&parent);
        }
    }
    DeferredContentPresentationSettings::default_timeline()
}
pub(crate) fn resolve_delay(target: &SparkObject) -> Duration {
    if !target.is_set(DeferredContentScheduling::delay_property()) {
        if let Some(parent) = target
            .to_ref()
            .cast::<StyledElement>()
            .and_then(|s| s.templated_parent())
        {
            return resolve_delay(&parent);
        }
    }
    DeferredContentScheduling::get_delay(target)
}
pub(crate) fn resolve_order(target: &SparkObject) -> i32 {
    if !target.is_set(DeferredContentScheduling::order_property()) {
        if let Some(parent) = target
            .to_ref()
            .cast::<StyledElement>()
            .and_then(|s| s.templated_parent())
        {
            return resolve_order(&parent);
        }
    }
    DeferredContentScheduling::get_order(target)
}
