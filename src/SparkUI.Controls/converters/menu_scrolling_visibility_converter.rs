use crate::primitives::ScrollBarVisibility;
use spark_ui_base::data::converters::{cast_value, IMultiValueConverter};
use spark_ui_base::data::core::{ValueType, ValueTypes};
use spark_ui_base::data::BindingError;
use spark_ui_base::utilities::CultureInfo;
use spark_ui_base::utilities::MathUtilities;
use spark_ui_base::{BoxedValue, SparkProperty};
use std::rc::Rc;

/// Decides whether a scroll button of a scrolling menu is shown: the values
/// are the scroll bar visibility, the offset, the extent and the viewport;
/// the parameter is the percentage of the scroll range at which the button
/// is no longer needed.
// Made only through `default` (`non_exhaustive`), which registers the casts of the converter.
#[non_exhaustive]
pub struct MenuScrollingVisibilityConverter;

impl Default for MenuScrollingVisibilityConverter {
    fn default() -> Self {
        register_casts!(Self);
        Self
    }
}

impl MenuScrollingVisibilityConverter {
    /// The shared instance of the converter.
    pub fn instance() -> Rc<MenuScrollingVisibilityConverter> {
        spark_ui_base::spark_thread_local! {
            static INSTANCE: Rc<MenuScrollingVisibilityConverter> = Rc::new(MenuScrollingVisibilityConverter::default());
        }
        INSTANCE.with(Rc::clone)
    }
}

impl IMultiValueConverter for MenuScrollingVisibilityConverter {
    fn convert(
        &self,
        values: &[Option<BoxedValue>],
        _target_type: ValueType,
        parameter: Option<&BoxedValue>,
        _culture: &CultureInfo,
    ) -> Result<Option<BoxedValue>, BindingError> {
        if parameter.cloned().and_then(ValueTypes::normalize).is_none() || values.len() != 4 {
            return Ok(Some(SparkProperty::unset_value()));
        }

        let (Some(visibility), Some(offset), Some(extent), Some(viewport)) = (
            cast_value::<ScrollBarVisibility>(values[0].as_ref()),
            cast_value::<f64>(values[1].as_ref()),
            cast_value::<f64>(values[2].as_ref()),
            cast_value::<f64>(values[3].as_ref()),
        ) else {
            return Ok(Some(SparkProperty::unset_value()));
        };

        if visibility == ScrollBarVisibility::Auto {
            if MathUtilities::are_close(extent, viewport) {
                return Ok(Some(Rc::new(false)));
            }

            let target = if let Some(d) = cast_value::<f64>(parameter) {
                d
            } else if let Some(s) = cast_value::<String>(parameter) {
                s.trim().parse::<f64>().map_err(|_| {
                    BindingError::message(format!(
                        "The input string '{s}' was not in a correct format."
                    ))
                })?
            } else {
                return Ok(Some(SparkProperty::unset_value()));
            };

            // Calculate the percent so that we can see if we are near the
            // edge of the range.
            let percent = MathUtilities::clamp(offset * 100.0 / (extent - viewport), 0.0, 100.0);

            if MathUtilities::are_close(percent, target) {
                // We are at the end of the range, so no need for this button
                // to be shown.
                return Ok(Some(Rc::new(false)));
            }

            return Ok(Some(Rc::new(true)));
        }

        if visibility == ScrollBarVisibility::Visible {
            return Ok(Some(Rc::new(true)));
        }

        Ok(Some(Rc::new(false)))
    }
}
