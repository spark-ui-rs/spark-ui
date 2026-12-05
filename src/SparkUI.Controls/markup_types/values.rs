//! Markup metadata of the value types of this crate and of the types that
//! convert from text: their `Parse(string)`, their public constructors and
//! their static values, as the managed original declares them.

use crate::{
    AcrylicPlatformCompensationLevels, AutoSuggestBoxQuerySubmittedEventArgs,
    AutoSuggestBoxSuggestionChosenEventArgs, AutoSuggestBoxTextChangedEventArgs,
    AutoSuggestionBoxTextChangeReason, GridLength, GridUnitType, InfoBarCloseReason,
    InfoBarClosedEventArgs, InfoBarClosingEventArgs, InfoBarOpenedEventArgs, InfoBarSeverity,
    NumberBoxSpinButtonPlacementMode, NumberBoxValidationMode, NumberBoxValueChangedEventArgs,
    Symbol, TextLayoutRoundingPlacement, TickList, WindowTransparencyLevel,
    WindowTransparencyLevelCollection,
};
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::media::MediaCollection;
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
use spark_ui_base::spark_markup_type;

spark_markup_type!(struct GridLength {
    namespace: "SparkUI.Controls",
    handles: [GridLength],
    parse: GridLength::parse,
    constructors: [
        () => GridLength::default,
        (f64) => GridLength::from_pixels,
        (f64, GridUnitType) => GridLength::new,
    ],
    static_properties: [
        Auto: GridLength { get: GridLength::auto },
        Star: GridLength { get: GridLength::star },
    ],
    properties: [
        Value: f64 { get: |g: &GridLength| g.value() },
        GridUnitType: GridUnitType { get: |g: &GridLength| g.grid_unit_type() },
        IsAbsolute: bool { get: |g: &GridLength| g.is_absolute() },
        IsAuto: bool { get: |g: &GridLength| g.is_auto() },
        IsStar: bool { get: |g: &GridLength| g.is_star() },
    ],
});

/// A transparency level from its name. (The managed original has no `Parse`:
/// its markup compiler looks the name up among the static values of the type.)
fn parse_transparency_level(s: &str) -> Result<WindowTransparencyLevel, String> {
    match s.trim() {
        "None" => Ok(WindowTransparencyLevel::none()),
        "Transparent" => Ok(WindowTransparencyLevel::transparent()),
        "Blur" => Ok(WindowTransparencyLevel::blur()),
        "AcrylicBlur" => Ok(WindowTransparencyLevel::acrylic_blur()),
        "Mica" => Ok(WindowTransparencyLevel::mica()),
        other => Err(format!(
            "Unable to parse \"{other}\" as a window transparency level."
        )),
    }
}

/// A comma-separated list of transparency levels.
fn parse_transparency_levels(s: &str) -> Result<WindowTransparencyLevelCollection, String> {
    let levels: Result<Vec<_>, _> = s
        .split(',')
        .filter(|part| !part.trim().is_empty())
        .map(parse_transparency_level)
        .collect();
    levels.map(WindowTransparencyLevelCollection::new)
}

spark_markup_type!(class WindowTransparencyLevelCollection {
    namespace: "SparkUI.Controls",
    handles: [WindowTransparencyLevelCollection, Option<WindowTransparencyLevelCollection>],
    parse: parse_transparency_levels,
});

spark_markup_type!(struct WindowTransparencyLevel {
    namespace: "SparkUI.Controls",
    handles: [WindowTransparencyLevel],
    parse: parse_transparency_level,
    static_properties: [
        None: WindowTransparencyLevel { get: WindowTransparencyLevel::none },
        Transparent: WindowTransparencyLevel { get: WindowTransparencyLevel::transparent },
        Blur: WindowTransparencyLevel { get: WindowTransparencyLevel::blur },
        AcrylicBlur: WindowTransparencyLevel { get: WindowTransparencyLevel::acrylic_blur },
        Mica: WindowTransparencyLevel { get: WindowTransparencyLevel::mica },
    ],
    constructors: [() => WindowTransparencyLevel::none],
});

spark_markup_type!(struct AcrylicPlatformCompensationLevels {
    namespace: "SparkUI.Controls",
    handles: [AcrylicPlatformCompensationLevels],
    constructors: [() => AcrylicPlatformCompensationLevels::default, (f64, f64, f64) => AcrylicPlatformCompensationLevels::new],
});

// The list of numbers of the `Ticks` properties (the notifying list of `double` in the
// managed original): it derives from the list of numbers, whose members fill it, so that
// the text of a `Ticks` attribute (`"0,20,25"`) is the list of its numbers.
spark_markup_type!(class TickList {
    namespace: "SparkUI.Controls",
    handles: [TickList, Option<TickList>],
    base: MediaCollection<f64>,
    constructors: [() => TickList::new],
});

/// The types declared in this file.
pub(super) const TYPES: &[&MarkupType] = &[
    <GridLength as MarkupTyped>::MARKUP,
    <WindowTransparencyLevel as MarkupTyped>::MARKUP,
    <WindowTransparencyLevelCollection as MarkupTyped>::MARKUP,
    <AcrylicPlatformCompensationLevels as MarkupTyped>::MARKUP,
    <TickList as MarkupTyped>::MARKUP,
    // Declared next to the type (a spark-ui addition, not in the managed original).
    <TextLayoutRoundingPlacement as MarkupTyped>::MARKUP,
    // WinUI's Symbol, declared next to the type (docs/porting/winui-controls.md).
    <Symbol as MarkupTyped>::MARKUP,
    // The enumerations and the event arguments of WinUI's InfoBar, declared next to the types.
    <InfoBarSeverity as MarkupTyped>::MARKUP,
    <InfoBarCloseReason as MarkupTyped>::MARKUP,
    <InfoBarClosingEventArgs as MarkupTyped>::MARKUP,
    <InfoBarClosedEventArgs as MarkupTyped>::MARKUP,
    <InfoBarOpenedEventArgs as MarkupTyped>::MARKUP,
    // WinUI's input controls, declared next to the types (docs/porting/winui-controls.md).
    <NumberBoxSpinButtonPlacementMode as MarkupTyped>::MARKUP,
    <NumberBoxValidationMode as MarkupTyped>::MARKUP,
    <NumberBoxValueChangedEventArgs as MarkupTyped>::MARKUP,
    <AutoSuggestionBoxTextChangeReason as MarkupTyped>::MARKUP,
    <AutoSuggestBoxTextChangedEventArgs as MarkupTyped>::MARKUP,
    <AutoSuggestBoxSuggestionChosenEventArgs as MarkupTyped>::MARKUP,
    <AutoSuggestBoxQuerySubmittedEventArgs as MarkupTyped>::MARKUP,
    // WinUI's PagerControl, declared next to the types (G2 of #418).
    <crate::PagerControlDisplayMode as MarkupTyped>::MARKUP,
    <crate::PagerControlButtonVisibility as MarkupTyped>::MARKUP,
    <crate::PagerControlSelectedIndexChangedEventArgs as MarkupTyped>::MARKUP,
    // The WinUI materials (winui-materials.md), declared next to the types.
    <crate::media::ApplicationTheme as MarkupTyped>::MARKUP,
    <crate::media::RevealBrushState as MarkupTyped>::MARKUP,
    <crate::media::FocusVisualKind as MarkupTyped>::MARKUP,
    // WinUI's ZoomMode of the scroll viewer (docs/porting/winui-composition.md, phase 7).
    <crate::ZoomMode as MarkupTyped>::MARKUP,
    // WinUI's ListView (docs/porting/winui-calculator-gaps.md, LV-1).
    <crate::ListViewSelectionMode as MarkupTyped>::MARKUP,
    <crate::ScrollIntoViewAlignment as MarkupTyped>::MARKUP,
    <crate::ListViewReorderMode as MarkupTyped>::MARKUP,
    <crate::IncrementalLoadingTrigger as MarkupTyped>::MARKUP,
    <crate::ItemsUpdatingScrollMode as MarkupTyped>::MARKUP,
    <crate::GroupHeaderPlacement as MarkupTyped>::MARKUP,
    <crate::ItemClickEventArgs as MarkupTyped>::MARKUP,
    <crate::ListViewItemTemplateSettings as MarkupTyped>::MARKUP,
    <crate::GridViewItemTemplateSettings as MarkupTyped>::MARKUP,
    // WinUI's Pivot (docs/porting/winui-calculator-gaps.md, PV-1).
    <crate::PivotHeaderFocusVisualPlacement as MarkupTyped>::MARKUP,
    <crate::PivotSlideInAnimationGroup as MarkupTyped>::MARKUP,
    <crate::PivotItemEventArgs as MarkupTyped>::MARKUP,
    // WinUI's SwipeControl (docs/porting/winui-calculator-gaps.md, SW-1).
    <crate::SwipeMode as MarkupTyped>::MARKUP,
    <crate::SwipeBehaviorOnInvoked as MarkupTyped>::MARKUP,
    <crate::SwipeItemInvokedEventArgs as MarkupTyped>::MARKUP,
    // WinUI's EasingMode of the storyboard easing functions (docs/porting/winui-calculator-gaps.md).
    <crate::animation::EasingMode as MarkupTyped>::MARKUP,
];

/// Registers what the untyped value conversions need of the types of this file that
/// no first use shows: the nullable forms and the casts of the types that members of
/// markup types hold (compiled markup converts a value for such a member before it
/// sets it, and setting it registers nothing). Every other type registers when it is
/// first used ([`ValueTypeRegistration`](spark_ui_base::data::core::ValueTypeRegistration)).
pub(super) fn register_value_types() {
    ValueTypes::register_nullable::<GridLength>();
    // A tick list is the list of numbers it derives from: the same list, so that the
    // members of the list (`Capacity`, `Add`) are reached through the tick list.
    ValueTypes::register_cast::<TickList, MediaCollection<f64>>(|ticks| {
        MediaCollection::from_list(ticks.list().clone())
    });
}

/// Registers every type of this file that registers when it is first used: what the
/// tables of types (`type-tables`) register at start-up.
pub(super) fn register_value_type_table() {
    ValueTypes::register_used::<WindowTransparencyLevel>();
    ValueTypes::register_used::<WindowTransparencyLevelCollection>();
    ValueTypes::register_used::<AcrylicPlatformCompensationLevels>();
    ValueTypes::register_used::<TickList>();
    ValueTypes::register_used::<TextLayoutRoundingPlacement>();
    ValueTypes::register_used::<Symbol>();
    ValueTypes::register_used::<InfoBarSeverity>();
    ValueTypes::register_used::<crate::ZoomMode>();
    ValueTypes::register_used::<crate::ListViewSelectionMode>();
    ValueTypes::register_used::<crate::ScrollIntoViewAlignment>();
    ValueTypes::register_used::<crate::ListViewReorderMode>();
    ValueTypes::register_used::<crate::IncrementalLoadingTrigger>();
    ValueTypes::register_used::<crate::ItemsUpdatingScrollMode>();
    ValueTypes::register_used::<crate::GroupHeaderPlacement>();
    ValueTypes::register_used::<crate::PivotHeaderFocusVisualPlacement>();
    ValueTypes::register_used::<crate::PivotSlideInAnimationGroup>();
    ValueTypes::register_used::<crate::SwipeMode>();
    ValueTypes::register_used::<crate::SwipeBehaviorOnInvoked>();
    ValueTypes::register_used::<crate::animation::EasingMode>();
    ValueTypes::register_used::<InfoBarCloseReason>();
    ValueTypes::register_used::<NumberBoxSpinButtonPlacementMode>();
    ValueTypes::register_used::<NumberBoxValidationMode>();
    ValueTypes::register_used::<AutoSuggestionBoxTextChangeReason>();
    ValueTypes::register_used::<crate::PagerControlDisplayMode>();
    ValueTypes::register_used::<crate::PagerControlButtonVisibility>();
    ValueTypes::register_used::<crate::media::ApplicationTheme>();
    ValueTypes::register_used::<crate::media::RevealBrushState>();
    ValueTypes::register_used::<crate::media::FocusVisualKind>();
    ValueTypes::register_used::<GridLength>();
}

impl spark_ui_base::data::core::ValueTypeRegistration for WindowTransparencyLevel {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<WindowTransparencyLevel>();
        ValueTypes::register_display::<WindowTransparencyLevel>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for WindowTransparencyLevelCollection {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<WindowTransparencyLevelCollection>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for AcrylicPlatformCompensationLevels {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<AcrylicPlatformCompensationLevels>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for TickList {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<TickList>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for TextLayoutRoundingPlacement {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<TextLayoutRoundingPlacement>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for Symbol {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<Symbol>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for InfoBarSeverity {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<InfoBarSeverity>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::ListViewSelectionMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::ListViewSelectionMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::ScrollIntoViewAlignment {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::ScrollIntoViewAlignment>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::ListViewReorderMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::ListViewReorderMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::IncrementalLoadingTrigger {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::IncrementalLoadingTrigger>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::ItemsUpdatingScrollMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::ItemsUpdatingScrollMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::GroupHeaderPlacement {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::GroupHeaderPlacement>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::PivotHeaderFocusVisualPlacement {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::PivotHeaderFocusVisualPlacement>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::PivotSlideInAnimationGroup {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::PivotSlideInAnimationGroup>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::SwipeMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::SwipeMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::SwipeBehaviorOnInvoked {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::SwipeBehaviorOnInvoked>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::animation::EasingMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::animation::EasingMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::ZoomMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::ZoomMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for InfoBarCloseReason {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<InfoBarCloseReason>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for NumberBoxSpinButtonPlacementMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<NumberBoxSpinButtonPlacementMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for NumberBoxValidationMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<NumberBoxValidationMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for AutoSuggestionBoxTextChangeReason {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<AutoSuggestionBoxTextChangeReason>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::PagerControlDisplayMode {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::PagerControlDisplayMode>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::PagerControlButtonVisibility {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::PagerControlButtonVisibility>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::media::ApplicationTheme {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::media::ApplicationTheme>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::media::RevealBrushState {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::media::RevealBrushState>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for crate::media::FocusVisualKind {
    fn register_value_conversions() {
        ValueTypes::register_nullable::<crate::media::FocusVisualKind>();
    }
}

impl spark_ui_base::data::core::ValueTypeRegistration for GridLength {
    fn register_value_conversions() {
        // The text of a value (its `ToString()` in the managed original).
        ValueTypes::register_display::<GridLength>();
    }
}
