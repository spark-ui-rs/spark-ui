//! WinUI's key frame animations: `DoubleAnimationUsingKeyFrames`, `ColorAnimationUsingKeyFrames`,
//! `PointAnimationUsingKeyFrames` with their `Discrete`, `Linear`, `Spline` and `Easing` key
//! frames, and `ObjectAnimationUsingKeyFrames` with `DiscreteObjectKeyFrame`
//! (`Microsoft.UI.Xaml.Media.Animation`; `dxaml/xcp/core/animation/animation.cpp`,
//! `KeyFrame.cpp` of microsoft-ui-xaml commit `7e4b0c2096be402f51cc8f7d203ebf67cff183d0`; MIT,
//! Copyright (c) Microsoft Corporation, see NOTICE.md).

use super::{EasingFunctionBase, Timeline};
use spark_ui_base::animation::{KeyFrameEase, KeySpline, SignedDuration};
use spark_ui_base::collections::SparkList;
use spark_ui_base::media::Color;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties, BoxedValue,
    Point, Ref, SparkObject, SparkObjectImpl, SparkProperty, StyledProperty,
};
use std::rc::Rc;

/// How a key frame reaches its value: the key frame class it is.
pub(crate) fn ease_of(frame: &SparkObject) -> KeyFrameEase {
    let spline = |spline: Option<Ref<KeySpline>>| match spline {
        Some(spline) => KeyFrameEase::Spline(spline),
        // A spline key frame without a spline is linear (WinUI's default spline is the line).
        None => KeyFrameEase::Linear,
    };
    let easing =
        |easing: Option<Ref<EasingFunctionBase>>| match easing.and_then(|easing| easing.curve()) {
            Some(curve) => KeyFrameEase::Easing(Rc::new(curve)),
            None => KeyFrameEase::Linear,
        };
    if let Some(frame) = frame.downcast_ref::<SplineDoubleKeyFrame>() {
        spline(frame.key_spline())
    } else if let Some(frame) = frame.downcast_ref::<SplineColorKeyFrame>() {
        spline(frame.key_spline())
    } else if let Some(frame) = frame.downcast_ref::<SplinePointKeyFrame>() {
        spline(frame.key_spline())
    } else if let Some(frame) = frame.downcast_ref::<EasingDoubleKeyFrame>() {
        easing(frame.easing_function())
    } else if let Some(frame) = frame.downcast_ref::<EasingColorKeyFrame>() {
        easing(frame.easing_function())
    } else if let Some(frame) = frame.downcast_ref::<EasingPointKeyFrame>() {
        easing(frame.easing_function())
    } else if frame.downcast_ref::<LinearDoubleKeyFrame>().is_some()
        || frame.downcast_ref::<LinearColorKeyFrame>().is_some()
        || frame.downcast_ref::<LinearPointKeyFrame>().is_some()
    {
        KeyFrameEase::Linear
    } else {
        KeyFrameEase::Discrete
    }
}

/// The base class of the key frames of a `f64` property (WinUI's `DoubleKeyFrame`): a `Value` reached at a
/// `KeyTime`.
#[repr(C)]
pub struct DoubleKeyFrame {
    base: SparkObject,
}

spark_class!(DoubleKeyFrame: SparkObject);
spark_class_info!(DoubleKeyFrame { markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(DoubleKeyFrame: SparkObjectImpl);

spark_properties! { impl DoubleKeyFrame {
    /// Defines the `KeyTime` property: when the value is reached, from the start of the
    /// animation. Default zero.
    pub fn key_time_property() -> StyledProperty<SignedDuration> {
        SparkProperty::register::<DoubleKeyFrame, _>("KeyTime", SignedDuration::ZERO)
    }

    /// Defines the `Value` property: the value of the key frame.
    pub fn value_property() -> StyledProperty<f64> {
        SparkProperty::register::<DoubleKeyFrame, _>("Value", f64::default())
    }
} }

impl DoubleKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn key_time(&self) -> SignedDuration {
        self.get_value(Self::key_time_property())
    }

    pub fn set_key_time(&self, value: SignedDuration) {
        self.set_value(Self::key_time_property(), value);
    }

    pub fn value(&self) -> f64 {
        self.get_value(Self::value_property())
    }

    pub fn set_frame_value(&self, value: f64) {
        self.set_value(Self::value_property(), value);
    }
}

/// Holds the value before it until its key time, then jumps.
#[repr(C)]
pub struct DiscreteDoubleKeyFrame {
    base: DoubleKeyFrame,
}

spark_class!(DiscreteDoubleKeyFrame: DoubleKeyFrame);
spark_class_info!(DiscreteDoubleKeyFrame {
    new: DiscreteDoubleKeyFrame::new,
    markup: { namespace: "SparkUI.Controls" },
});
spark_impl_classes!(DiscreteDoubleKeyFrame: SparkObjectImpl);

impl DiscreteDoubleKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: DoubleKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: f64) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Interpolates linearly from the value before it.
#[repr(C)]
pub struct LinearDoubleKeyFrame {
    base: DoubleKeyFrame,
}

spark_class!(LinearDoubleKeyFrame: DoubleKeyFrame);
spark_class_info!(LinearDoubleKeyFrame { new: LinearDoubleKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(LinearDoubleKeyFrame: SparkObjectImpl);

impl LinearDoubleKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: DoubleKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: f64) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Interpolates along a `KeySpline` from the value before it (WinUI's `SplineDoubleKeyFrame`).
#[repr(C)]
pub struct SplineDoubleKeyFrame {
    base: DoubleKeyFrame,
}

spark_class!(SplineDoubleKeyFrame: DoubleKeyFrame);
spark_class_info!(SplineDoubleKeyFrame { new: SplineDoubleKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(SplineDoubleKeyFrame: SparkObjectImpl);

spark_properties! { impl SplineDoubleKeyFrame {
    /// Defines the `KeySpline` property: the Bezier curve of the progress. Default `None`
    /// (linear).
    pub fn key_spline_property() -> StyledProperty<Option<Ref<KeySpline>>> {
        SparkProperty::register::<SplineDoubleKeyFrame, _>("KeySpline", None)
    }
} }

impl SplineDoubleKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: DoubleKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn key_spline(&self) -> Option<Ref<KeySpline>> {
        self.get_value(Self::key_spline_property())
    }

    pub fn set_key_spline(&self, value: Option<Ref<KeySpline>>) {
        self.set_value(Self::key_spline_property(), value);
    }
}

/// Interpolates with an easing function from the value before it (WinUI's `EasingDoubleKeyFrame`).
#[repr(C)]
pub struct EasingDoubleKeyFrame {
    base: DoubleKeyFrame,
}

spark_class!(EasingDoubleKeyFrame: DoubleKeyFrame);
spark_class_info!(EasingDoubleKeyFrame { new: EasingDoubleKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(EasingDoubleKeyFrame: SparkObjectImpl);

spark_properties! { impl EasingDoubleKeyFrame {
    /// Defines the `EasingFunction` property. Default `None` (linear).
    pub fn easing_function_property() -> StyledProperty<Option<Ref<EasingFunctionBase>>> {
        SparkProperty::register::<EasingDoubleKeyFrame, _>("EasingFunction", None)
    }
} }

impl EasingDoubleKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: DoubleKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn easing_function(&self) -> Option<Ref<EasingFunctionBase>> {
        self.get_value(Self::easing_function_property())
    }

    pub fn set_easing_function(&self, value: Option<Ref<EasingFunctionBase>>) {
        self.set_value(Self::easing_function_property(), value);
    }
}

/// Animates a `f64` property through its `KeyFrames` (WinUI's `DoubleAnimationUsingKeyFrames`).
///
/// Before the first key frame the value goes from the value the property has when the
/// animation begins; after the last it holds the last value. With an automatic `Duration`
/// the animation lasts until its last key time. `EnableDependentAnimation` is accepted and
/// has no effect.
#[repr(C)]
pub struct DoubleAnimationUsingKeyFrames {
    base: Timeline,
    key_frames: SparkList<Ref<DoubleKeyFrame>>,
}

spark_class!(DoubleAnimationUsingKeyFrames: Timeline);
spark_class_info!(DoubleAnimationUsingKeyFrames {
    new: DoubleAnimationUsingKeyFrames::new,
    markup: {
        namespace: "SparkUI.Controls",
        content: KeyFrames,
        properties: [
            KeyFrames: SparkList<Ref<DoubleKeyFrame>> { get: DoubleAnimationUsingKeyFrames::key_frames },
        ],
    },
});
spark_impl_classes!(DoubleAnimationUsingKeyFrames: SparkObjectImpl);

spark_properties! { impl DoubleAnimationUsingKeyFrames {
    /// Defines the `EnableDependentAnimation` property (no effect). Default `false`.
    pub fn enable_dependent_animation_property() -> StyledProperty<bool> {
        SparkProperty::register::<DoubleAnimationUsingKeyFrames, _>("EnableDependentAnimation", false)
    }
} }

impl DoubleAnimationUsingKeyFrames {
    pub fn construct() -> Self {
        Self {
            base: Timeline::construct(),
            key_frames: SparkList::new(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The key frames (in any order: they are sorted by their key times).
    pub fn key_frames(&self) -> SparkList<Ref<DoubleKeyFrame>> {
        self.key_frames.clone()
    }

    pub fn enable_dependent_animation(&self) -> bool {
        self.get_value(Self::enable_dependent_animation_property())
    }

    pub fn set_enable_dependent_animation(&self, value: bool) {
        self.set_value(Self::enable_dependent_animation_property(), value);
    }
}

/// The base class of the key frames of a `Color` property (WinUI's `ColorKeyFrame`): a `Value` reached at a
/// `KeyTime`.
#[repr(C)]
pub struct ColorKeyFrame {
    base: SparkObject,
}

spark_class!(ColorKeyFrame: SparkObject);
spark_class_info!(ColorKeyFrame { markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(ColorKeyFrame: SparkObjectImpl);

spark_properties! { impl ColorKeyFrame {
    /// Defines the `KeyTime` property: when the value is reached, from the start of the
    /// animation. Default zero.
    pub fn key_time_property() -> StyledProperty<SignedDuration> {
        SparkProperty::register::<ColorKeyFrame, _>("KeyTime", SignedDuration::ZERO)
    }

    /// Defines the `Value` property: the value of the key frame.
    pub fn value_property() -> StyledProperty<Color> {
        SparkProperty::register::<ColorKeyFrame, _>("Value", Color::default())
    }
} }

impl ColorKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn key_time(&self) -> SignedDuration {
        self.get_value(Self::key_time_property())
    }

    pub fn set_key_time(&self, value: SignedDuration) {
        self.set_value(Self::key_time_property(), value);
    }

    pub fn value(&self) -> Color {
        self.get_value(Self::value_property())
    }

    pub fn set_frame_value(&self, value: Color) {
        self.set_value(Self::value_property(), value);
    }
}

/// Holds the value before it until its key time, then jumps.
#[repr(C)]
pub struct DiscreteColorKeyFrame {
    base: ColorKeyFrame,
}

spark_class!(DiscreteColorKeyFrame: ColorKeyFrame);
spark_class_info!(DiscreteColorKeyFrame {
    new: DiscreteColorKeyFrame::new,
    markup: { namespace: "SparkUI.Controls" },
});
spark_impl_classes!(DiscreteColorKeyFrame: SparkObjectImpl);

impl DiscreteColorKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: ColorKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: Color) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Interpolates linearly from the value before it.
#[repr(C)]
pub struct LinearColorKeyFrame {
    base: ColorKeyFrame,
}

spark_class!(LinearColorKeyFrame: ColorKeyFrame);
spark_class_info!(LinearColorKeyFrame { new: LinearColorKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(LinearColorKeyFrame: SparkObjectImpl);

impl LinearColorKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: ColorKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: Color) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Interpolates along a `KeySpline` from the value before it (WinUI's `SplineColorKeyFrame`).
#[repr(C)]
pub struct SplineColorKeyFrame {
    base: ColorKeyFrame,
}

spark_class!(SplineColorKeyFrame: ColorKeyFrame);
spark_class_info!(SplineColorKeyFrame { new: SplineColorKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(SplineColorKeyFrame: SparkObjectImpl);

spark_properties! { impl SplineColorKeyFrame {
    /// Defines the `KeySpline` property: the Bezier curve of the progress. Default `None`
    /// (linear).
    pub fn key_spline_property() -> StyledProperty<Option<Ref<KeySpline>>> {
        SparkProperty::register::<SplineColorKeyFrame, _>("KeySpline", None)
    }
} }

impl SplineColorKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: ColorKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn key_spline(&self) -> Option<Ref<KeySpline>> {
        self.get_value(Self::key_spline_property())
    }

    pub fn set_key_spline(&self, value: Option<Ref<KeySpline>>) {
        self.set_value(Self::key_spline_property(), value);
    }
}

/// Interpolates with an easing function from the value before it (WinUI's `EasingColorKeyFrame`).
#[repr(C)]
pub struct EasingColorKeyFrame {
    base: ColorKeyFrame,
}

spark_class!(EasingColorKeyFrame: ColorKeyFrame);
spark_class_info!(EasingColorKeyFrame { new: EasingColorKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(EasingColorKeyFrame: SparkObjectImpl);

spark_properties! { impl EasingColorKeyFrame {
    /// Defines the `EasingFunction` property. Default `None` (linear).
    pub fn easing_function_property() -> StyledProperty<Option<Ref<EasingFunctionBase>>> {
        SparkProperty::register::<EasingColorKeyFrame, _>("EasingFunction", None)
    }
} }

impl EasingColorKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: ColorKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn easing_function(&self) -> Option<Ref<EasingFunctionBase>> {
        self.get_value(Self::easing_function_property())
    }

    pub fn set_easing_function(&self, value: Option<Ref<EasingFunctionBase>>) {
        self.set_value(Self::easing_function_property(), value);
    }
}

/// Animates a `Color` property through its `KeyFrames` (WinUI's `ColorAnimationUsingKeyFrames`).
///
/// Before the first key frame the value goes from the value the property has when the
/// animation begins; after the last it holds the last value. With an automatic `Duration`
/// the animation lasts until its last key time. `EnableDependentAnimation` is accepted and
/// has no effect.
#[repr(C)]
pub struct ColorAnimationUsingKeyFrames {
    base: Timeline,
    key_frames: SparkList<Ref<ColorKeyFrame>>,
}

spark_class!(ColorAnimationUsingKeyFrames: Timeline);
spark_class_info!(ColorAnimationUsingKeyFrames {
    new: ColorAnimationUsingKeyFrames::new,
    markup: {
        namespace: "SparkUI.Controls",
        content: KeyFrames,
        properties: [
            KeyFrames: SparkList<Ref<ColorKeyFrame>> { get: ColorAnimationUsingKeyFrames::key_frames },
        ],
    },
});
spark_impl_classes!(ColorAnimationUsingKeyFrames: SparkObjectImpl);

spark_properties! { impl ColorAnimationUsingKeyFrames {
    /// Defines the `EnableDependentAnimation` property (no effect). Default `false`.
    pub fn enable_dependent_animation_property() -> StyledProperty<bool> {
        SparkProperty::register::<ColorAnimationUsingKeyFrames, _>("EnableDependentAnimation", false)
    }
} }

impl ColorAnimationUsingKeyFrames {
    pub fn construct() -> Self {
        Self {
            base: Timeline::construct(),
            key_frames: SparkList::new(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The key frames (in any order: they are sorted by their key times).
    pub fn key_frames(&self) -> SparkList<Ref<ColorKeyFrame>> {
        self.key_frames.clone()
    }

    pub fn enable_dependent_animation(&self) -> bool {
        self.get_value(Self::enable_dependent_animation_property())
    }

    pub fn set_enable_dependent_animation(&self, value: bool) {
        self.set_value(Self::enable_dependent_animation_property(), value);
    }
}

/// The base class of the key frames of a `Point` property (WinUI's `PointKeyFrame`): a `Value` reached at a
/// `KeyTime`.
#[repr(C)]
pub struct PointKeyFrame {
    base: SparkObject,
}

spark_class!(PointKeyFrame: SparkObject);
spark_class_info!(PointKeyFrame { markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(PointKeyFrame: SparkObjectImpl);

spark_properties! { impl PointKeyFrame {
    /// Defines the `KeyTime` property: when the value is reached, from the start of the
    /// animation. Default zero.
    pub fn key_time_property() -> StyledProperty<SignedDuration> {
        SparkProperty::register::<PointKeyFrame, _>("KeyTime", SignedDuration::ZERO)
    }

    /// Defines the `Value` property: the value of the key frame.
    pub fn value_property() -> StyledProperty<Point> {
        SparkProperty::register::<PointKeyFrame, _>("Value", Point::default())
    }
} }

impl PointKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn key_time(&self) -> SignedDuration {
        self.get_value(Self::key_time_property())
    }

    pub fn set_key_time(&self, value: SignedDuration) {
        self.set_value(Self::key_time_property(), value);
    }

    pub fn value(&self) -> Point {
        self.get_value(Self::value_property())
    }

    pub fn set_frame_value(&self, value: Point) {
        self.set_value(Self::value_property(), value);
    }
}

/// Holds the value before it until its key time, then jumps.
#[repr(C)]
pub struct DiscretePointKeyFrame {
    base: PointKeyFrame,
}

spark_class!(DiscretePointKeyFrame: PointKeyFrame);
spark_class_info!(DiscretePointKeyFrame {
    new: DiscretePointKeyFrame::new,
    markup: { namespace: "SparkUI.Controls" },
});
spark_impl_classes!(DiscretePointKeyFrame: SparkObjectImpl);

impl DiscretePointKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: PointKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: Point) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Interpolates linearly from the value before it.
#[repr(C)]
pub struct LinearPointKeyFrame {
    base: PointKeyFrame,
}

spark_class!(LinearPointKeyFrame: PointKeyFrame);
spark_class_info!(LinearPointKeyFrame { new: LinearPointKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(LinearPointKeyFrame: SparkObjectImpl);

impl LinearPointKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: PointKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: Point) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Interpolates along a `KeySpline` from the value before it (WinUI's `SplinePointKeyFrame`).
#[repr(C)]
pub struct SplinePointKeyFrame {
    base: PointKeyFrame,
}

spark_class!(SplinePointKeyFrame: PointKeyFrame);
spark_class_info!(SplinePointKeyFrame { new: SplinePointKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(SplinePointKeyFrame: SparkObjectImpl);

spark_properties! { impl SplinePointKeyFrame {
    /// Defines the `KeySpline` property: the Bezier curve of the progress. Default `None`
    /// (linear).
    pub fn key_spline_property() -> StyledProperty<Option<Ref<KeySpline>>> {
        SparkProperty::register::<SplinePointKeyFrame, _>("KeySpline", None)
    }
} }

impl SplinePointKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: PointKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn key_spline(&self) -> Option<Ref<KeySpline>> {
        self.get_value(Self::key_spline_property())
    }

    pub fn set_key_spline(&self, value: Option<Ref<KeySpline>>) {
        self.set_value(Self::key_spline_property(), value);
    }
}

/// Interpolates with an easing function from the value before it (WinUI's `EasingPointKeyFrame`).
#[repr(C)]
pub struct EasingPointKeyFrame {
    base: PointKeyFrame,
}

spark_class!(EasingPointKeyFrame: PointKeyFrame);
spark_class_info!(EasingPointKeyFrame { new: EasingPointKeyFrame::new, markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(EasingPointKeyFrame: SparkObjectImpl);

spark_properties! { impl EasingPointKeyFrame {
    /// Defines the `EasingFunction` property. Default `None` (linear).
    pub fn easing_function_property() -> StyledProperty<Option<Ref<EasingFunctionBase>>> {
        SparkProperty::register::<EasingPointKeyFrame, _>("EasingFunction", None)
    }
} }

impl EasingPointKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: PointKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn easing_function(&self) -> Option<Ref<EasingFunctionBase>> {
        self.get_value(Self::easing_function_property())
    }

    pub fn set_easing_function(&self, value: Option<Ref<EasingFunctionBase>>) {
        self.set_value(Self::easing_function_property(), value);
    }
}

/// Animates a `Point` property through its `KeyFrames` (WinUI's `PointAnimationUsingKeyFrames`).
///
/// Before the first key frame the value goes from the value the property has when the
/// animation begins; after the last it holds the last value. With an automatic `Duration`
/// the animation lasts until its last key time. `EnableDependentAnimation` is accepted and
/// has no effect.
#[repr(C)]
pub struct PointAnimationUsingKeyFrames {
    base: Timeline,
    key_frames: SparkList<Ref<PointKeyFrame>>,
}

spark_class!(PointAnimationUsingKeyFrames: Timeline);
spark_class_info!(PointAnimationUsingKeyFrames {
    new: PointAnimationUsingKeyFrames::new,
    markup: {
        namespace: "SparkUI.Controls",
        content: KeyFrames,
        properties: [
            KeyFrames: SparkList<Ref<PointKeyFrame>> { get: PointAnimationUsingKeyFrames::key_frames },
        ],
    },
});
spark_impl_classes!(PointAnimationUsingKeyFrames: SparkObjectImpl);

spark_properties! { impl PointAnimationUsingKeyFrames {
    /// Defines the `EnableDependentAnimation` property (no effect). Default `false`.
    pub fn enable_dependent_animation_property() -> StyledProperty<bool> {
        SparkProperty::register::<PointAnimationUsingKeyFrames, _>("EnableDependentAnimation", false)
    }
} }

impl PointAnimationUsingKeyFrames {
    pub fn construct() -> Self {
        Self {
            base: Timeline::construct(),
            key_frames: SparkList::new(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The key frames (in any order: they are sorted by their key times).
    pub fn key_frames(&self) -> SparkList<Ref<PointKeyFrame>> {
        self.key_frames.clone()
    }

    pub fn enable_dependent_animation(&self) -> bool {
        self.get_value(Self::enable_dependent_animation_property())
    }

    pub fn set_enable_dependent_animation(&self, value: bool) {
        self.set_value(Self::enable_dependent_animation_property(), value);
    }
}

/// The base class of the key frames of an object animation (WinUI's `ObjectKeyFrame`): a
/// `Value` of any type, set at a `KeyTime`.
///
/// A value written as text in markup (`Value="False"`) is converted to the type of the animated
/// property when the animation begins.
#[repr(C)]
pub struct ObjectKeyFrame {
    base: SparkObject,
}

spark_class!(ObjectKeyFrame: SparkObject);
spark_class_info!(ObjectKeyFrame { markup: { namespace: "SparkUI.Controls" } });
spark_impl_classes!(ObjectKeyFrame: SparkObjectImpl);

spark_properties! { impl ObjectKeyFrame {
    /// Defines the `KeyTime` property: when the value is set, from the start of the animation.
    /// Default zero.
    pub fn key_time_property() -> StyledProperty<SignedDuration> {
        SparkProperty::register::<ObjectKeyFrame, _>("KeyTime", SignedDuration::ZERO)
    }

    /// Defines the `Value` property. Default `None` (null).
    pub fn value_property() -> StyledProperty<Option<BoxedValue>> {
        SparkProperty::register::<ObjectKeyFrame, _>("Value", None)
    }
} }

impl ObjectKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn key_time(&self) -> SignedDuration {
        self.get_value(Self::key_time_property())
    }

    pub fn set_key_time(&self, value: SignedDuration) {
        self.set_value(Self::key_time_property(), value);
    }

    pub fn value(&self) -> Option<BoxedValue> {
        self.get_value(Self::value_property())
    }

    pub fn set_frame_value(&self, value: Option<BoxedValue>) {
        self.set_value(Self::value_property(), value);
    }
}

/// Sets its value at its key time (WinUI's `DiscreteObjectKeyFrame`).
#[repr(C)]
pub struct DiscreteObjectKeyFrame {
    base: ObjectKeyFrame,
}

spark_class!(DiscreteObjectKeyFrame: ObjectKeyFrame);
spark_class_info!(DiscreteObjectKeyFrame {
    new: DiscreteObjectKeyFrame::new,
    markup: { namespace: "SparkUI.Controls" },
});
spark_impl_classes!(DiscreteObjectKeyFrame: SparkObjectImpl);

impl DiscreteObjectKeyFrame {
    pub fn construct() -> Self {
        Self {
            base: ObjectKeyFrame::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a key frame of `value` at `key_time`.
    pub fn with(key_time: SignedDuration, value: Option<BoxedValue>) -> Ref<Self> {
        let frame = Self::new();
        frame.set_key_time(key_time);
        frame.set_frame_value(value);
        frame
    }
}

/// Sets a property of any type to the values of its `KeyFrames` (WinUI's
/// `ObjectAnimationUsingKeyFrames`; every key frame is discrete).
#[repr(C)]
pub struct ObjectAnimationUsingKeyFrames {
    base: Timeline,
    key_frames: SparkList<Ref<ObjectKeyFrame>>,
}

spark_class!(ObjectAnimationUsingKeyFrames: Timeline);
spark_class_info!(ObjectAnimationUsingKeyFrames {
    new: ObjectAnimationUsingKeyFrames::new,
    markup: {
        namespace: "SparkUI.Controls",
        content: KeyFrames,
        properties: [
            KeyFrames: SparkList<Ref<ObjectKeyFrame>> { get: ObjectAnimationUsingKeyFrames::key_frames },
        ],
    },
});
spark_impl_classes!(ObjectAnimationUsingKeyFrames: SparkObjectImpl);

impl ObjectAnimationUsingKeyFrames {
    pub fn construct() -> Self {
        Self {
            base: Timeline::construct(),
            key_frames: SparkList::new(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The key frames (in any order: they are sorted by their key times).
    pub fn key_frames(&self) -> SparkList<Ref<ObjectKeyFrame>> {
        self.key_frames.clone()
    }
}
