//! Conversions between the interop structs/enums and the toolkit types.

use crate::interop::*;
use crate::spk_string::SpkString;
use spark_ui_base::input::platform::ClipboardError;
use spark_ui_base::input::raw::{RawDragEventType, RawKeyEventType, RawPointerEventType};
use spark_ui_base::input::{Key, PhysicalKey, RawInputModifiers, StandardCursorType};
use spark_ui_base::{PixelPoint, PixelRect, Point, Rect, Size};
use spark_ui_controls::{WindowDecorations, WindowResizeReason, WindowState};
use spark_ui_microcom::{ComPtr, HResult};

pub(crate) fn to_spark_point(pt: SpkPoint) -> Point {
    Point::new(pt.x, pt.y)
}

pub(crate) fn to_spark_pixel_point(pt: SpkPoint) -> PixelPoint {
    PixelPoint::new(pt.x as i32, pt.y as i32)
}

pub(crate) fn to_spk_point(pt: Point) -> SpkPoint {
    SpkPoint { x: pt.x, y: pt.y }
}

pub(crate) fn pixel_point_to_spk_point(pt: PixelPoint) -> SpkPoint {
    SpkPoint {
        x: pt.x as f64,
        y: pt.y as f64,
    }
}

pub(crate) fn to_spk_rect(rect: Rect) -> SpkRect {
    SpkRect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

pub(crate) fn to_spk_size(size: Size) -> SpkSize {
    SpkSize {
        width: size.width,
        height: size.height,
    }
}

/// Wraps a string into a COM string object for native code.
#[allow(dead_code)]
pub(crate) fn to_spk_string(s: Option<&str>) -> Option<ComPtr<ISpkString>> {
    s.map(|s| ISpkString::from_impl(SpkString::new(s)))
}

pub(crate) fn to_spark_size(size: SpkSize) -> Size {
    Size::new(size.width, size.height)
}

#[allow(dead_code)]
pub(crate) fn to_spark_rect(rect: SpkRect) -> Rect {
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}

pub(crate) fn to_spark_pixel_rect(rect: SpkRect) -> PixelRect {
    PixelRect::new(
        rect.x as i32,
        rect.y as i32,
        rect.width as i32,
        rect.height as i32,
    )
}

// --- enum conversions (plain casts in the reference implementation) ---------

/// The key of a native key event; unknown values map to [`Key::None`].
pub(crate) fn to_key(key: SpkKey) -> Key {
    Key::from_value(key.0).unwrap_or(Key::None)
}

/// The physical key of a native key event; unknown values map to
/// [`PhysicalKey::None`].
pub(crate) fn to_physical_key(key: SpkPhysicalKey) -> PhysicalKey {
    PhysicalKey::from_value(key.0).unwrap_or(PhysicalKey::None)
}

/// The modifiers of a native input event. The bit values are shared, so
/// every bit is carried over.
pub(crate) fn to_raw_input_modifiers(modifiers: SpkInputModifiers) -> RawInputModifiers {
    RawInputModifiers::from_bits_retain(modifiers.0)
}

pub(crate) fn to_raw_key_event_type(type_: SpkRawKeyEventType) -> RawKeyEventType {
    if type_ == SpkRawKeyEventType::KeyUp {
        RawKeyEventType::KeyUp
    } else {
        RawKeyEventType::KeyDown
    }
}

/// The pointer event type of a native mouse event, or `None` for a value
/// the toolkit does not know.
pub(crate) fn to_raw_pointer_event_type(
    type_: SpkRawMouseEventType,
) -> Option<RawPointerEventType> {
    Some(match type_.0 {
        0 => RawPointerEventType::LeaveWindow,
        1 => RawPointerEventType::LeftButtonDown,
        2 => RawPointerEventType::LeftButtonUp,
        3 => RawPointerEventType::RightButtonDown,
        4 => RawPointerEventType::RightButtonUp,
        5 => RawPointerEventType::MiddleButtonDown,
        6 => RawPointerEventType::MiddleButtonUp,
        7 => RawPointerEventType::XButton1Down,
        8 => RawPointerEventType::XButton1Up,
        9 => RawPointerEventType::XButton2Down,
        10 => RawPointerEventType::XButton2Up,
        11 => RawPointerEventType::Move,
        12 => RawPointerEventType::Wheel,
        13 => RawPointerEventType::NonClientLeftButtonDown,
        14 => RawPointerEventType::TouchBegin,
        15 => RawPointerEventType::TouchUpdate,
        16 => RawPointerEventType::TouchEnd,
        17 => RawPointerEventType::TouchCancel,
        18 => RawPointerEventType::Magnify,
        19 => RawPointerEventType::Rotate,
        20 => RawPointerEventType::Swipe,
        _ => return None,
    })
}

pub(crate) fn to_raw_drag_event_type(type_: SpkDragEventType) -> RawDragEventType {
    match type_.0 {
        1 => RawDragEventType::DragOver,
        2 => RawDragEventType::DragLeave,
        3 => RawDragEventType::Drop,
        _ => RawDragEventType::DragEnter,
    }
}

pub(crate) fn to_window_resize_reason(reason: SpkPlatformResizeReason) -> WindowResizeReason {
    match reason.0 {
        1 => WindowResizeReason::User,
        2 => WindowResizeReason::Application,
        3 => WindowResizeReason::Layout,
        4 => WindowResizeReason::DpiChange,
        _ => WindowResizeReason::Unspecified,
    }
}

pub(crate) fn to_spk_resize_reason(reason: WindowResizeReason) -> SpkPlatformResizeReason {
    SpkPlatformResizeReason(reason as i32)
}

pub(crate) fn to_window_state(state: SpkWindowState) -> WindowState {
    match state.0 {
        1 => WindowState::Minimized,
        2 => WindowState::Maximized,
        3 => WindowState::FullScreen,
        _ => WindowState::Normal,
    }
}

pub(crate) fn to_spk_window_state(state: WindowState) -> SpkWindowState {
    SpkWindowState(state as i32)
}

pub(crate) fn to_spk_decorations(decorations: WindowDecorations) -> SystemDecorations {
    SystemDecorations(decorations as i32)
}

pub(crate) fn to_spk_cursor_type(cursor_type: StandardCursorType) -> SpkStandardCursorType {
    SpkStandardCursorType(cursor_type as i32)
}

/// Unwraps the result of a native call.
///
/// A failed `HRESULT` is what the reference implementation surfaces as a COM
/// exception, so it is a panic here; inside a native callback the panic is
/// carried to the run loop frame (see `callback_base`).
pub(crate) trait ComResultExt<T> {
    #[track_caller]
    fn check(self) -> T;
}

impl<T> ComResultExt<T> for Result<T, HResult> {
    #[track_caller]
    fn check(self) -> T {
        match self {
            Ok(value) => value,
            Err(error) => panic!("Native call failed: {error}"),
        }
    }
}

/// A failed `HRESULT` of a native clipboard call is what the reference
/// implementation surfaces as a COM exception from the clipboard operation
/// that made the call: it becomes the error of that operation.
pub(crate) trait ClipboardResultExt<T> {
    fn clipboard_check(self) -> Result<T, ClipboardError>;
}

impl<T> ClipboardResultExt<T> for Result<T, HResult> {
    fn clipboard_check(self) -> Result<T, ClipboardError> {
        self.map_err(to_clipboard_error)
    }
}

/// The clipboard error of a failed native clipboard call.
pub(crate) fn to_clipboard_error(error: HResult) -> ClipboardError {
    ClipboardError::platform(error.0 as i32, format!("Native call failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_clipboard_calls_become_platform_errors() {
        use spark_ui_base::input::platform::ClipboardErrorKind;

        assert_eq!(Ok(3), Ok::<i32, HResult>(3).clipboard_check());

        let error = Err::<i32, HResult>(HResult::FAIL)
            .clipboard_check()
            .expect_err("the failed call");
        assert_eq!(ClipboardErrorKind::Platform, error.kind());
        assert_eq!(Some(HResult::FAIL.0 as i32), error.code());
        assert_eq!(
            format!("Native call failed: {}", HResult::FAIL),
            error.message()
        );
    }

    #[test]
    fn struct_conversions() {
        assert_eq!(
            to_spark_point(SpkPoint { x: 1.5, y: -2.25 }),
            Point::new(1.5, -2.25)
        );
        // Pixel conversions truncate toward zero, like the reference casts.
        assert_eq!(
            to_spark_pixel_point(SpkPoint { x: 10.9, y: -3.9 }),
            PixelPoint::new(10, -3)
        );
        assert_eq!(
            to_spk_point(Point::new(4.0, 5.0)),
            SpkPoint { x: 4.0, y: 5.0 }
        );
        assert_eq!(
            pixel_point_to_spk_point(PixelPoint::new(7, -8)),
            SpkPoint { x: 7.0, y: -8.0 }
        );
        assert_eq!(
            to_spk_rect(Rect::new(1.0, 2.0, 3.0, 4.0)),
            SpkRect {
                x: 1.0,
                y: 2.0,
                width: 3.0,
                height: 4.0
            }
        );
        assert_eq!(
            to_spk_size(Size::new(3.0, 4.0)),
            SpkSize {
                width: 3.0,
                height: 4.0
            }
        );
        assert_eq!(
            to_spark_size(SpkSize {
                width: 3.0,
                height: 4.0
            }),
            Size::new(3.0, 4.0)
        );
        assert_eq!(
            to_spark_rect(SpkRect {
                x: 1.0,
                y: 2.0,
                width: 3.0,
                height: 4.0
            }),
            Rect::new(1.0, 2.0, 3.0, 4.0)
        );
        assert_eq!(
            to_spark_pixel_rect(SpkRect {
                x: 0.9,
                y: 25.0,
                width: 1728.7,
                height: 1117.2
            }),
            PixelRect::new(0, 25, 1728, 1117)
        );
    }

    #[test]
    fn keys_share_their_numeric_values() {
        assert_eq!(to_key(SpkKey::SpkKeyNone), Key::None);
        assert_eq!(to_key(SpkKey::SpkKeyReturn), Key::Return);
        assert_eq!(to_key(SpkKey::SpkKeyEnter), Key::Return);
        assert_eq!(to_key(SpkKey::SpkKeyEscape), Key::Escape);
        assert_eq!(to_key(SpkKey::SpkKeySpace), Key::Space);
        assert_eq!(to_key(SpkKey::SpkKeyLeft), Key::Left);
        assert_eq!(to_key(SpkKey::SpkKeyD0), Key::D0);
        assert_eq!(to_key(SpkKey::SpkKeyA), Key::A);
        assert_eq!(to_key(SpkKey::SpkKeyZ), Key::Z);
        assert_eq!(to_key(SpkKey::SpkKeyF1), Key::F1);
        assert_eq!(to_key(SpkKey::SpkKeyLeftShift), Key::LeftShift);
        assert_eq!(to_key(SpkKey::SpkKeyLWin), Key::LWin);
        assert_eq!(to_key(SpkKey(-12345)), Key::None);

        // Every value the toolkit knows maps to itself.
        for value in 0..400 {
            if let Some(key) = Key::from_value(value) {
                assert_eq!(to_key(SpkKey(value)).value(), key.value());
            }
            if let Some(key) = PhysicalKey::from_value(value) {
                assert_eq!(to_physical_key(SpkPhysicalKey(value)).value(), key.value());
            }
        }
    }

    #[test]
    fn physical_keys_share_their_numeric_values() {
        assert_eq!(
            to_physical_key(SpkPhysicalKey::SpkPhysicalKeyNone),
            PhysicalKey::None
        );
        assert_eq!(
            to_physical_key(SpkPhysicalKey::SpkPhysicalKeyA),
            PhysicalKey::A
        );
        assert_eq!(
            to_physical_key(SpkPhysicalKey::SpkPhysicalKeyEnter),
            PhysicalKey::Enter
        );
        assert_eq!(
            to_physical_key(SpkPhysicalKey::SpkPhysicalKeySpace),
            PhysicalKey::Space
        );
        assert_eq!(
            to_physical_key(SpkPhysicalKey::SpkPhysicalKeyArrowLeft),
            PhysicalKey::ArrowLeft
        );
        assert_eq!(to_physical_key(SpkPhysicalKey(-1)), PhysicalKey::None);
    }

    #[test]
    fn modifiers_share_their_bits() {
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::SpkInputModifiersNone),
            RawInputModifiers::NONE
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::Alt),
            RawInputModifiers::ALT
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::Control),
            RawInputModifiers::CONTROL
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::Shift),
            RawInputModifiers::SHIFT
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::Windows),
            RawInputModifiers::META
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::LeftMouseButton),
            RawInputModifiers::LEFT_MOUSE_BUTTON
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::RightMouseButton),
            RawInputModifiers::RIGHT_MOUSE_BUTTON
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::MiddleMouseButton),
            RawInputModifiers::MIDDLE_MOUSE_BUTTON
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::XButton1MouseButton),
            RawInputModifiers::X_BUTTON_1_MOUSE_BUTTON
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::XButton2MouseButton),
            RawInputModifiers::X_BUTTON_2_MOUSE_BUTTON
        );
        assert_eq!(
            to_raw_input_modifiers(SpkInputModifiers::Windows | SpkInputModifiers::Shift),
            RawInputModifiers::META | RawInputModifiers::SHIFT
        );
    }

    #[test]
    fn pointer_event_types() {
        use RawPointerEventType as T;
        let expected = [
            (SpkRawMouseEventType::LeaveWindow, T::LeaveWindow),
            (SpkRawMouseEventType::LeftButtonDown, T::LeftButtonDown),
            (SpkRawMouseEventType::LeftButtonUp, T::LeftButtonUp),
            (SpkRawMouseEventType::RightButtonDown, T::RightButtonDown),
            (SpkRawMouseEventType::RightButtonUp, T::RightButtonUp),
            (SpkRawMouseEventType::MiddleButtonDown, T::MiddleButtonDown),
            (SpkRawMouseEventType::MiddleButtonUp, T::MiddleButtonUp),
            (SpkRawMouseEventType::XButton1Down, T::XButton1Down),
            (SpkRawMouseEventType::XButton1Up, T::XButton1Up),
            (SpkRawMouseEventType::XButton2Down, T::XButton2Down),
            (SpkRawMouseEventType::XButton2Up, T::XButton2Up),
            (SpkRawMouseEventType::Move, T::Move),
            (SpkRawMouseEventType::Wheel, T::Wheel),
            (
                SpkRawMouseEventType::NonClientLeftButtonDown,
                T::NonClientLeftButtonDown,
            ),
            (SpkRawMouseEventType::TouchBegin, T::TouchBegin),
            (SpkRawMouseEventType::TouchUpdate, T::TouchUpdate),
            (SpkRawMouseEventType::TouchEnd, T::TouchEnd),
            (SpkRawMouseEventType::TouchCancel, T::TouchCancel),
            (SpkRawMouseEventType::Magnify, T::Magnify),
            (SpkRawMouseEventType::Rotate, T::Rotate),
            (SpkRawMouseEventType::Swipe, T::Swipe),
        ];
        for (native, toolkit) in expected {
            assert_eq!(to_raw_pointer_event_type(native), Some(toolkit));
        }
        assert_eq!(to_raw_pointer_event_type(SpkRawMouseEventType(21)), None);
        assert_eq!(to_raw_pointer_event_type(SpkRawMouseEventType(-1)), None);
    }

    #[test]
    fn drag_event_types() {
        assert_eq!(
            to_raw_drag_event_type(SpkDragEventType::Enter),
            RawDragEventType::DragEnter
        );
        assert_eq!(
            to_raw_drag_event_type(SpkDragEventType::Over),
            RawDragEventType::DragOver
        );
        assert_eq!(
            to_raw_drag_event_type(SpkDragEventType::Leave),
            RawDragEventType::DragLeave
        );
        assert_eq!(
            to_raw_drag_event_type(SpkDragEventType::Drop),
            RawDragEventType::Drop
        );
    }

    #[test]
    fn key_event_types() {
        assert_eq!(
            to_raw_key_event_type(SpkRawKeyEventType::KeyDown),
            RawKeyEventType::KeyDown
        );
        assert_eq!(
            to_raw_key_event_type(SpkRawKeyEventType::KeyUp),
            RawKeyEventType::KeyUp
        );
    }

    #[test]
    fn window_enums() {
        assert_eq!(
            to_window_resize_reason(SpkPlatformResizeReason::ResizeUnspecified),
            WindowResizeReason::Unspecified
        );
        assert_eq!(
            to_window_resize_reason(SpkPlatformResizeReason::ResizeUser),
            WindowResizeReason::User
        );
        assert_eq!(
            to_window_resize_reason(SpkPlatformResizeReason::ResizeApplication),
            WindowResizeReason::Application
        );
        assert_eq!(
            to_window_resize_reason(SpkPlatformResizeReason::ResizeLayout),
            WindowResizeReason::Layout
        );
        assert_eq!(
            to_window_resize_reason(SpkPlatformResizeReason::ResizeDpiChange),
            WindowResizeReason::DpiChange
        );
        for reason in [
            WindowResizeReason::Unspecified,
            WindowResizeReason::User,
            WindowResizeReason::Application,
            WindowResizeReason::Layout,
            WindowResizeReason::DpiChange,
        ] {
            assert_eq!(
                to_window_resize_reason(to_spk_resize_reason(reason)),
                reason
            );
        }

        for state in [
            WindowState::Normal,
            WindowState::Minimized,
            WindowState::Maximized,
            WindowState::FullScreen,
        ] {
            assert_eq!(to_window_state(to_spk_window_state(state)), state);
        }
        assert_eq!(
            to_spk_window_state(WindowState::FullScreen),
            SpkWindowState::FullScreen
        );

        assert_eq!(
            to_spk_decorations(WindowDecorations::None),
            SystemDecorations::SystemDecorationsNone
        );
        assert_eq!(
            to_spk_decorations(WindowDecorations::BorderOnly),
            SystemDecorations::SystemDecorationsBorderOnly
        );
        assert_eq!(
            to_spk_decorations(WindowDecorations::Full),
            SystemDecorations::SystemDecorationsFull
        );
    }

    #[test]
    fn cursor_types() {
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::Arrow),
            SpkStandardCursorType::CursorArrow
        );
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::Ibeam),
            SpkStandardCursorType::CursorIbeam
        );
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::Hand),
            SpkStandardCursorType::CursorHand
        );
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::BottomSide),
            SpkStandardCursorType::CursorBottomSize
        );
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::BottomRightCorner),
            SpkStandardCursorType::CursorBottomRightCorner
        );
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::DragLink),
            SpkStandardCursorType::CursorDragLink
        );
        assert_eq!(
            to_spk_cursor_type(StandardCursorType::None),
            SpkStandardCursorType::CursorNone
        );
    }

    #[test]
    #[should_panic(expected = "Native call failed")]
    fn failed_native_calls_panic() {
        let result: Result<(), HResult> = Err(HResult::FAIL);
        result.check();
    }
}
