use super::decorator::Decorator;
use crate::media::{Brush, IBrush, Thickness};
use spark_ui_base::{spark_class, spark_property, BoxedValue, DirectProperty, SparkProperty, Ref, StyledProperty};
use std::rc::Rc;

/// A control which decorates a child with a border.
#[repr(C)]
pub struct Border {
    base: Decorator,
}

spark_class!(Border: Decorator);
spark_ui_base::spark_class_info!(Border { new: Border::new, interfaces: [Rc<dyn IBrush>, Rc<dyn spark_ui_base::IOther> => Border::as_other] });

spark_ui_base::spark_properties! { impl Border, also [Border::register_more] {
    spark_property!(
        /// Defines the `Background` property.
        pub fn background_property() -> StyledProperty<Option<Rc<dyn IBrush>>> {
            SparkProperty::register::<Border, _>("Background", None)
        }
    );

    spark_property!(
        pub(crate) fn thickness_property() -> DirectProperty<Border, f64> {
            SparkProperty::register_direct::<Border, _>("Thickness", |border| border.thickness(1.0), None, 0.0)
        }
    );

    spark_property!(
        pub fn child_property() -> StyledProperty<Option<Ref<spark_ui_base::Control>>> {
            Decorator::child_property().add_owner::<Border>()
        }
    );

    spark_property!(
        fn content_property() -> StyledProperty<Option<Ref<spark_ui_base::Control>>> {
            Self::child_property()
        }
    );
} }

impl Border {
    pub fn new() -> Ref<Border> {
        spark_ui_base::instantiate(Border { base: Decorator::construct() })
    }

    spark_property!(for Border; pub fn brush_property() -> StyledProperty<Option<Ref<Brush>>> {
        SparkProperty::register::<Border, _>("Brush", None)
    });

    spark_ui_base::spark_routed_event!(pub fn pressed_event() -> RoutedEvent<RoutedEventArgs> {
        RoutedEvent::register::<Border, _>("Pressed", RoutingStrategies::BUBBLE)
    });

    pub(crate) fn thickness(&self, scale: f64) -> f64 {
        // A class declared inside a function: the scanner reports it and does not read it.
        spark_class!(Local: Border);
        scale
    }

    pub fn with_name(name: String) -> Ref<Border> {
        let _ = name;
        Border::new()
    }

    pub fn tag(&self) -> Option<BoxedValue> {
        None
    }

    pub(crate) fn set_tag(&self, _value: Option<BoxedValue>) {}

    pub fn default_thickness() -> Thickness {
        Thickness::uniform(0.0)
    }

    fn set_default_thickness(_value: Thickness) -> Result<(), String> {
        Ok(())
    }

    /// Takes no index: not what the indexer of the metadata passes.
    pub fn brush_at(&self) -> Ref<Brush> {
        Brush::new()
    }
}
