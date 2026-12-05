//! spark-ui-native
//!
//! macOS native windowing backend: the Objective-C++ library in
//! `native/SparkUI.Native` (compiled and linked by `build.rs`), the raw
//! COM bindings generated from `spk.idl` and the platform implementation on
//! top of them: dispatcher, render timer, windows, popups, screens, cursors,
//! platform settings and the Metal and OpenGL platform graphics.
//!
//! An application selects the backend with
//! [`SparkNativePlatformExtensions::use_spark_native`] on its application
//! builder; a host without one calls [`SparkNativePlatform::initialize`].
//!
//! The crate is empty on every other target.

#[cfg(target_os = "macos")]
mod callback_base;
#[cfg(target_os = "macos")]
mod clipboard_data_format_helper;
#[cfg(target_os = "macos")]
mod clipboard_data_transfer;
#[cfg(target_os = "macos")]
mod clipboard_data_transfer_item;
#[cfg(target_os = "macos")]
mod clipboard_impl;
#[cfg(target_os = "macos")]
mod clipboard_read_session;
#[cfg(target_os = "macos")]
mod cursor;
#[cfg(target_os = "macos")]
mod data_transfer_item_to_spk_clipboard_data_item_wrapper;
#[cfg(target_os = "macos")]
mod data_transfer_to_spk_clipboard_data_source_wrapper;
#[cfg(target_os = "macos")]
mod deferred_framebuffer;
#[cfg(target_os = "macos")]
mod dispatcher_impl;
#[cfg(target_os = "macos")]
mod double_click_helper;
#[cfg(target_os = "macos")]
mod embeddable_top_level_impl;
#[cfg(target_os = "macos")]
mod extensions;
#[cfg(target_os = "macos")]
mod gpu_handle_wrap_feature;
#[cfg(target_os = "macos")]
mod helpers;
#[cfg(target_os = "macos")]
mod icon_loader;
#[cfg(target_os = "macos")]
mod mac_os_activatable_lifetime;
#[cfg(target_os = "macos")]
mod spark_native_application_platform;
#[cfg(target_os = "macos")]
mod spark_native_drag_source;
#[cfg(target_os = "macos")]
mod spark_native_gl_platform_graphics;
#[cfg(target_os = "macos")]
mod spark_native_menu_exporter;
#[cfg(target_os = "macos")]
mod spark_native_platform;
mod spark_native_platform_extensions;
#[cfg(target_os = "macos")]
mod spark_native_render_timer;
#[cfg(target_os = "macos")]
mod spark_native_text_input_method;
#[cfg(target_os = "macos")]
mod spk_automation_peer;
#[cfg(target_os = "macos")]
mod spk_dispatcher;
#[cfg(target_os = "macos")]
mod spk_menu;
#[cfg(target_os = "macos")]
mod spk_menu_item;
#[cfg(target_os = "macos")]
mod spk_string;

#[cfg(target_os = "macos")]
mod mac_os_mounted_volume_info_provider;
#[cfg(target_os = "macos")]
mod mac_os_native_menu_commands;
#[cfg(target_os = "macos")]
mod menu_action_callback;
#[cfg(target_os = "macos")]
mod metal;
#[cfg(target_os = "macos")]
mod native_control_host_impl;

#[cfg(target_os = "macos")]
mod native_platform_settings;
#[cfg(any(target_os = "macos", test))]
mod native_text_input_options;
#[cfg(target_os = "macos")]
mod platform_behavior_inhibition;
#[cfg(target_os = "macos")]
mod popup_impl;
#[cfg(target_os = "macos")]
mod predicate_callback;
#[cfg(target_os = "macos")]
mod screen_impl;
#[cfg(target_os = "macos")]
mod storage_item;

#[cfg(target_os = "macos")]
mod storage_provider_api;

#[cfg(target_os = "macos")]
mod storage_provider_impl;

#[cfg(target_os = "macos")]
mod top_level_impl;
#[cfg(target_os = "macos")]
mod tray_icon_impl;
#[cfg(target_os = "macos")]
mod window_impl;
#[cfg(target_os = "macos")]
mod window_impl_base;

pub use spark_native_platform_extensions::{
    MacOSPlatformOptions, SparkNativePlatformOptions, SparkNativeRenderingMode,
};

#[cfg(target_os = "macos")]
pub use self::{
    clipboard_impl::ClipboardImpl,
    cursor::{CursorFactory, SparkNativeCursor},
    dispatcher_impl::DispatcherImpl,
    embeddable_top_level_impl::EmbeddableTopLevelImpl,
    icon_loader::IconLoader,
    mac_os_activatable_lifetime::MacOSActivatableLifetime,
    mac_os_native_menu_commands::MacOSNativeMenuCommands,
    metal::{
        MetalDevice, MetalDrawingSession, MetalPlatformGraphics, MetalPlatformSurface,
        MetalRenderTarget,
    },
    native_platform_settings::NativePlatformSettings,
    platform_behavior_inhibition::PlatformBehaviorInhibition,
    popup_impl::PopupImpl,
    screen_impl::{NativeScreen, ScreenImpl},
    spark_native_application_platform::SparkNativeApplicationPlatform,
    spark_native_drag_source::SparkNativeDragSource,
    spark_native_gl_platform_graphics::{
        GlContext, GlDisplay, GlPlatformSurface, GlPlatformSurfaceRenderTarget,
        GlPlatformSurfaceRenderingSession, SparkNativeGlPlatformGraphics,
    },
    spark_native_menu_exporter::SparkNativeMenuExporter,
    spark_native_platform::SparkNativePlatform,
    spark_native_platform_extensions::SparkNativePlatformExtensions,
    spark_native_render_timer::SparkNativeRenderTimer,
    spark_native_text_input_method::SparkNativeTextInputMethod,
    spk_string::{
        spk_string_array_to_vec, spk_string_bytes, spk_string_to_string, SpkString, SpkStringArray,
    },
    top_level_impl::{MacOSTopLevelHandle, TopLevelFramebufferSurface, TopLevelImpl},
    tray_icon_impl::TrayIconImpl,
    window_impl::WindowImpl,
    window_impl_base::WindowBaseImpl,
};

/// Raw COM bindings generated from `spk.idl` by `microcom-codegen`.
#[cfg(target_os = "macos")]
#[allow(non_camel_case_types, non_snake_case, clippy::all)]
pub mod interop {
    include!(concat!(env!("OUT_DIR"), "/spk_interop.rs"));
    // The crate carries the native library: its compilation depends on the sources of the library
    // (see `build.rs`).
    include!(concat!(env!("OUT_DIR"), "/native_sources.rs"));

    extern "C" {
        /// Entry point of the native library (`main.mm`). Returns a new
        /// factory with one reference owned by the caller.
        pub fn CreateSparkNative() -> *mut ISparkNativeFactory;
    }

    impl ISpkWindowBase {
        /// `GetFrameSize` with the value the caller starts the result with:
        /// the native side leaves the result as it is when the window has no
        /// frame yet (it is not shown), and the reference starts it at
        /// (-1, -1) to tell that apart (`WindowImplBase.FrameSize`). The
        /// generated [`get_frame_size`](Self::get_frame_size) starts it at
        /// zero, which reads as a frame of no size.
        pub fn get_frame_size_from(
            &self,
            initial: SpkSize,
        ) -> Result<SpkSize, spark_ui_microcom::HResult> {
            let mut result = initial;
            // SAFETY: the slot of `GetFrameSize` of the table of this live
            // interface, with a place for the result that outlives the call.
            unsafe {
                spark_ui_microcom::HResult::check(((*self.vtbl).GetFrameSize)(
                    self as *const Self as *mut ::core::ffi::c_void,
                    &mut result,
                ))?;
            }
            Ok(result)
        }
    }

    /// Creates the native factory, the root object of the backend.
    pub fn create_spark_native() -> Option<ComPtr<ISparkNativeFactory>> {
        // SAFETY: the function returns null or an owned factory reference.
        unsafe { ComPtr::from_raw(CreateSparkNative()) }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod menu_tests;

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::interop::*;
    use spark_ui_microcom::{ComPtr, HResult, IUnknown, Interface};
    use std::cell::Cell;
    use std::ffi::CStr;
    use std::mem::size_of;
    use std::rc::Rc;

    const PTR: usize = size_of::<usize>();

    /// Slots are laid out linearly: IUnknown (3) + every interface in the
    /// chain, in declaration order (also for `cpp-virtual-inherits`).
    #[test]
    fn vtable_sizes() {
        assert_eq!(size_of::<ISpkStringVtbl>(), (3 + 2) * PTR);
        assert_eq!(size_of::<ISpkTopLevelVtbl>(), (3 + 16) * PTR);
        assert_eq!(size_of::<ISpkWindowBaseVtbl>(), (3 + 16 + 17) * PTR);
        assert_eq!(size_of::<ISpkPopupVtbl>(), (3 + 16 + 17 + 1) * PTR);
        assert_eq!(size_of::<ISpkWindowVtbl>(), (3 + 16 + 17 + 14) * PTR);
        assert_eq!(size_of::<ISpkWindowEventsVtbl>(), (3 + 11 + 3 + 3) * PTR);
        // The content hints are an interface of their own (R12 of winui-rich-text.md): the
        // vtable of the text input method is upstream's.
        assert_eq!(size_of::<ISpkTextInputMethodVtbl>(), (3 + 5) * PTR);
        assert_eq!(size_of::<ISpkTextInputMethodOptionsVtbl>(), (3 + 1) * PTR);
        assert_eq!(size_of::<ISpkWindow>(), PTR);
    }

    #[test]
    fn struct_layouts_match_cpp() {
        assert_eq!(size_of::<SpkSize>(), 16);
        assert_eq!(size_of::<SpkRect>(), 32);
        assert_eq!(size_of::<SpkColor>(), 4);
        assert_eq!(size_of::<SpkScreen>(), 32 + 32 + 4 + 4 + 4 + 4);
        assert_eq!(size_of::<SpkFramebuffer>(), 8 + 4 + 4 + 4 + 4 + 16 + 4 + 4);
        assert_eq!(size_of::<SpkKey>(), 4);
        assert_eq!(SpkLandmarkType::LandmarkNone.0, -1);
        assert_eq!(SpkLandmarkType::LandmarkBanner.0, 0);
        assert_eq!(SpkKey::SpkKeyEnter, SpkKey::SpkKeyReturn);
        assert_eq!(format!("{:?}", SpkWindowState(99)), "SpkWindowState(99)");
    }

    struct Source {
        calls: Rc<Cell<u32>>,
    }
    impl ISpkClipboardDataSourceImpl for Source {
        fn get_item_count(&self) -> i32 {
            self.calls.set(self.calls.get() + 1);
            7
        }
        fn get_item(&self, index: i32) -> Result<Option<ComPtr<ISpkClipboardDataItem>>, HResult> {
            if index == 0 {
                Ok(None)
            } else {
                Err(HResult::INVALIDARG)
            }
        }
    }

    /// Rust implementation called back through its own COM vtable.
    #[test]
    fn rust_callback_roundtrip() {
        let calls = Rc::new(Cell::new(0));
        let source = ISpkClipboardDataSource::from_impl(Source {
            calls: calls.clone(),
        });
        assert_eq!(source.get_item_count(), 7);
        assert_eq!(calls.get(), 1);
        assert_eq!(source.get_item(0), Ok(None));
        assert_eq!(source.get_item(3), Err(HResult::INVALIDARG));

        // QueryInterface: own IID (both spellings) and IUnknown, nothing else.
        assert!(source.cast::<ISpkClipboardDataSource>().is_ok());
        assert!(source.cast::<IUnknown>().is_ok());
        assert_eq!(
            source.cast::<ISpkClipboard>().unwrap_err(),
            HResult::NOINTERFACE
        );
        assert!(ISpkWindowEvents::matches_iid(&ISpkTopLevelEvents::IID));
        assert!(!ISpkTopLevelEvents::matches_iid(&ISpkWindowEvents::IID));
        assert_eq!(Rc::strong_count(&calls), 2);
        drop(source);
        assert_eq!(
            Rc::strong_count(&calls),
            1,
            "implementation dropped with the last reference"
        );
    }

    struct Peer;
    impl ISpkTextInputMethodClientImpl for Peer {
        fn set_preedit_text(&self, preedit_text: Option<&CStr>) {
            assert_eq!(preedit_text, Some(c"abc"));
        }
        fn select_in_surrounding_text(&self, start: i32, end: i32) {
            assert_eq!((start, end), (1, 2));
        }
    }

    #[test]
    fn rc_and_string_arguments() {
        let client = ISpkTextInputMethodClient::from_impl(Rc::new(Peer));
        client.set_preedit_text(Some(c"abc"));
        client.select_in_surrounding_text(1, 2);
    }

    /// Talks to the real native library without needing a window server
    /// connection: `GetMacOptions` only allocates a C++ object.
    #[test]
    fn native_factory_basic_calls() {
        let factory = create_spark_native().expect("factory");
        let options = factory.get_mac_options().expect("mac options");
        options.set_disable_set_process_name(1).unwrap();
        // Native QueryInterface with the IID as materialized by com.h.
        assert!(factory.cast::<ISparkNativeFactory>().is_ok());
        assert!(factory.cast::<IUnknown>().is_ok());
        assert_eq!(
            factory.cast::<ISpkWindow>().unwrap_err(),
            HResult::NOINTERFACE
        );
        let helper = factory
            .create_memory_management_helper()
            .unwrap()
            .expect("helper");
        drop(helper);
    }
}
