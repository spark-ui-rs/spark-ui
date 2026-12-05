//! The type table of this crate: its namespaces, its classes and what it
//! states about itself for markup.
//!
//! Types become known by name when they are initialised on a thread; this
//! list makes the ones that were never used known too (markup can name any
//! of them). Registration is explicit: an application (or the markup
//! loader) calls the `register_types()` of each crate it uses.
//!
//! Keep the list complete: every `spark_class!` and `spark_static_type!` of
//! the crate has an entry, under the namespace of the upstream type.

use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::{StaticType, TypeInfo};

/// The dotted namespaces of the modules of this crate. A type belongs to the
/// namespace of the longest module path that is a prefix of the path of its
/// declaring module.
const NAMESPACES: &[(&str, &str)] = &[
    ("spark_ui_controls", "SparkUI.Controls"),
    ("spark_ui_controls::animation", "SparkUI.Animation"),
    ("spark_ui_controls::app_builder", "SparkUI"),
    ("spark_ui_controls::application", "SparkUI"),
    (
        "spark_ui_controls::application_lifetimes",
        "SparkUI.Controls.ApplicationLifetimes",
    ),
    ("spark_ui_controls::automation", "SparkUI.Automation"),
    (
        "spark_ui_controls::automation::peers",
        "SparkUI.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::embeddable_control_root_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::expander_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::image_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::interop_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::label_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::native_control_host_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::progress_bar_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::radio_button_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::slider_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::thumb_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::peers::user_control_automation_peer",
        "SparkUI.Controls.Automation.Peers",
    ),
    (
        "spark_ui_controls::automation::provider",
        "SparkUI.Automation.Provider",
    ),
    ("spark_ui_controls::chrome", "SparkUI.Controls.Chrome"),
    (
        "spark_ui_controls::converters",
        "SparkUI.Controls.Converters",
    ),
    ("spark_ui_controls::diagnostics", "SparkUI.Diagnostics"),
    ("spark_ui_controls::documents", "SparkUI.Controls.Documents"),
    ("spark_ui_controls::embedding", "SparkUI.Controls.Embedding"),
    (
        "spark_ui_controls::flyouts::flyout_base",
        "SparkUI.Controls.Primitives",
    ),
    (
        "spark_ui_controls::flyouts::popup_flyout_base",
        "SparkUI.Controls.Primitives",
    ),
    ("spark_ui_controls::media", "SparkUI.Media"),
    ("spark_ui_controls::metadata", "SparkUI.Controls.Metadata"),
    ("spark_ui_controls::mixins", "SparkUI.Controls.Mixins"),
    ("spark_ui_controls::navigation", "SparkUI.Navigation"),
    (
        "spark_ui_controls::notifications",
        "SparkUI.Controls.Notifications",
    ),
    ("spark_ui_controls::numeric_up_down", "SparkUI.Controls"),
    ("spark_ui_controls::page", "SparkUI.Controls"),
    ("spark_ui_controls::pull_to_refresh", "SparkUI.Controls"),
    (
        "spark_ui_controls::pull_to_refresh::refresh_info_provider",
        "SparkUI.Controls.PullToRefresh",
    ),
    (
        "spark_ui_controls::pull_to_refresh::scrollable_pull_gesture_recognizer",
        "SparkUI.Controls.PullToRefresh",
    ),
    ("spark_ui_controls::pips_pager", "SparkUI.Controls"),
    (
        "spark_ui_controls::pips_pager::pips_pager_template_settings",
        "SparkUI.Controls.Primitives",
    ),
    ("spark_ui_controls::platform", "SparkUI.Controls.Platform"),
    (
        "spark_ui_controls::platform::mac_os_properties",
        "SparkUI.Controls",
    ),
    (
        "spark_ui_controls::platform::x11_properties",
        "SparkUI.Controls",
    ),
    (
        "spark_ui_controls::platform::win32_properties",
        "SparkUI.Controls",
    ),
    (
        "spark_ui_controls::platform::in_process_drag_source",
        "SparkUI.Platform",
    ),
    (
        "spark_ui_controls::embedding::offscreen",
        "SparkUI.Controls.Embedding.Offscreen",
    ),
    ("spark_ui_controls::url_opened_event_args", "SparkUI"),
    (
        "spark_ui_controls::system_font_app_builder_extension",
        "SparkUI",
    ),
    (
        "spark_ui_controls::platform::platform_feedback",
        "SparkUI.Controls",
    ),
    (
        "spark_ui_controls::presenters",
        "SparkUI.Controls.Presenters",
    ),
    (
        "spark_ui_controls::primitives",
        "SparkUI.Controls.Primitives",
    ),
    ("spark_ui_controls::shapes", "SparkUI.Controls.Shapes"),
    (
        "spark_ui_controls::split_view::split_view_template_settings",
        "SparkUI.Controls.Primitives",
    ),
    ("spark_ui_controls::templates", "SparkUI.Controls.Templates"),
    ("spark_ui_controls::utils", "SparkUI.Controls.Utils"),
];

/// What this crate states about itself for markup: its assembly name and
/// the namespaces the XML namespace of the framework maps to.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Controls",
    crate_name: "spark_ui_controls",
    xmlns_definitions: &[
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Automation",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Embedding",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Presenters",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Primitives",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Shapes",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Templates",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Notifications",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Chrome",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Documents",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Media",
        },
    ],
    xmlns_prefixes: &[],
    metadata: &[],
};

macro_rules! types {
    ($($type_:ty),* $(,)?) => {
        &[$(<$type_ as StaticType>::TYPE),*]
    };
}

/// Registers the namespaces and the types of this crate (and of the crates
/// it is built on) with the table of known types ([`TypeInfo::find`]).
/// Cheap and idempotent; nothing is initialised until a type is used or
/// looked into.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_base::register_types();
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        MarkupAssembly::register_table(&ASSEMBLY);
        crate::markup_types::register();
    });
}

pub(crate) const TYPES: &[&TypeInfo] = types![
    // spark-ui
    crate::application::Application,
    // SparkUI.Animation
    crate::animation::ConnectedAnimationProxy,
    crate::animation::ConnectedAnimationService,
    // SparkUI.Automation
    crate::automation::AutomationProperties,
    // SparkUI.Automation.Peers
    crate::automation::peers::AutoSuggestBoxAutomationPeer,
    crate::automation::peers::AutomationPeer,
    crate::automation::peers::ButtonAutomationPeer,
    crate::automation::peers::CarouselPageAutomationPeer,
    crate::automation::peers::ComboBoxAutomationPeer,
    crate::automation::peers::ContentControlAutomationPeer,
    crate::automation::peers::ContentPageAutomationPeer,
    crate::automation::peers::ControlAutomationPeer,
    crate::automation::peers::DrawerPageAutomationPeer,
    crate::automation::peers::InfoBarAutomationPeer,
    crate::automation::peers::TitleBarAutomationPeer,
    crate::automation::peers::ItemsControlAutomationPeer,
    crate::automation::peers::ListBoxAutomationPeer,
    crate::automation::peers::ListItemAutomationPeer,
    crate::automation::peers::MenuItemAutomationPeer,
    crate::automation::peers::NativeMenuBarAutomationPeer,
    crate::automation::peers::NavigationViewAutomationPeer,
    crate::automation::peers::NavigationViewItemAutomationPeer,
    crate::automation::peers::NavigationPageAutomationPeer,
    crate::automation::peers::NoneAutomationPeer,
    crate::automation::peers::NumberBoxAutomationPeer,
    crate::automation::peers::NumericUpDownAutomationPeer,
    crate::automation::peers::PipsPagerAutomationPeer,
    crate::automation::peers::PopupAutomationPeer,
    crate::automation::peers::PopupRootAutomationPeer,
    crate::automation::peers::ProgressRingAutomationPeer,
    crate::automation::peers::RadioButtonsAutomationPeer,
    crate::automation::peers::RangeBaseAutomationPeer,
    crate::automation::peers::RatingControlAutomationPeer,
    crate::automation::peers::PersonPictureAutomationPeer,
    crate::automation::peers::PagerControlAutomationPeer,
    crate::automation::peers::ScrollBarAutomationPeer,
    crate::automation::peers::ScrollViewerAutomationPeer,
    crate::automation::peers::SelectingItemsControlAutomationPeer,
    crate::automation::peers::SplitButtonAutomationPeer,
    crate::automation::peers::TabbedPageAutomationPeer,
    crate::automation::peers::TextBlockAutomationPeer,
    crate::automation::peers::TextBoxAutomationPeer,
    crate::automation::peers::ToggleButtonAutomationPeer,
    crate::automation::peers::ToggleSplitButtonAutomationPeer,
    crate::automation::peers::ToolTipAutomationPeer,
    crate::automation::peers::TreeViewAutomationPeer,
    crate::automation::peers::TreeViewItemAutomationPeer,
    crate::automation::peers::UnrealizedElementAutomationPeer,
    crate::automation::peers::UnrealizedSelectionPeer,
    crate::automation::peers::WindowAutomationPeer,
    crate::automation::peers::WindowBaseAutomationPeer,
    // SparkUI.Controls.Automation.Peers
    crate::automation::peers::EmbeddableControlRootAutomationPeer,
    crate::automation::peers::ExpanderAutomationPeer,
    crate::automation::peers::ImageAutomationPeer,
    crate::automation::peers::InteropAutomationPeer,
    crate::automation::peers::LabelAutomationPeer,
    crate::automation::peers::NativeControlHostPeer,
    crate::automation::peers::ProgressBarAutomationPeer,
    crate::automation::peers::RadioButtonAutomationPeer,
    crate::automation::peers::SliderAutomationPeer,
    crate::automation::peers::ThumbAutomationPeer,
    crate::automation::peers::UserControlAutomationPeer,
    // SparkUI.Controls
    crate::auto_suggest_box::AutoSuggestBox,
    crate::border::Border,
    crate::button::Button,
    crate::button_spinner::ButtonSpinner,
    crate::canvas::Canvas,
    crate::carousel::Carousel,
    crate::check_box::CheckBox,
    crate::column_definition::ColumnDefinition,
    crate::combo_box::ComboBox,
    crate::combo_box_item::ComboBoxItem,
    crate::content_control::ContentControl,
    crate::context_menu::ContextMenu,
    crate::control::Control,
    crate::data_validation_errors::DataValidationErrors,
    crate::top_level_host_peers::DecorationsOverlaysAutomationPeer,
    crate::decorator::Decorator,
    crate::definition_base::DefinitionBase,
    crate::design::Design,
    crate::dock_panel::DockPanel,
    crate::drop_down_button::DropDownButton,
    crate::expander::Expander,
    crate::experimental_acrylic_border::ExperimentalAcrylicBorder,
    crate::flyouts::Flyout,
    crate::flyouts::FlyoutPresenter,
    crate::font_icon::FontIcon,
    crate::icon_source::FontIconSource,
    crate::icon_source::IconSource,
    crate::flyouts::MenuFlyout,
    crate::flyouts::MenuFlyoutPresenter,
    crate::frame::Frame,
    crate::frame_page::FramePage,
    crate::media::DesktopAcrylicBackdrop,
    crate::media::MicaBackdrop,
    crate::media::RevealBackgroundBrush,
    crate::media::RevealBorderBrush,
    crate::media::RevealBorderLight,
    crate::media::RevealBrush,
    crate::media::RevealHoverLight,
    crate::media::SystemBackdrop,
    crate::media::XamlAmbientLight,
    crate::grid::Grid,
    crate::grid::GridLinesRenderer,
    crate::grid_splitter::GridSplitter,
    crate::group_box::GroupBox,
    crate::hotkey_manager::HotKeyManager,
    crate::hyperlink_button::HyperlinkButton,
    crate::icon_element::IconElement,
    crate::image::Image,
    crate::info_badge::InfoBadge,
    crate::info_bar::InfoBar,
    // --- pivot (WinUI, docs/porting/winui-calculator-gaps.md, PV-1) ---
    crate::pivot::Pivot,
    crate::pivot::PivotItem,
    crate::pivot::PivotPanel,
    crate::pivot::PivotHeaderItem,
    crate::pivot::PivotHeaderPanel,
    crate::title_bar::TitleBar,
    crate::items_control::ItemsControl,
    crate::label::Label,
    crate::top_level_host_decorations::LayerWrapper,
    crate::layout_transform_control::LayoutTransformControl,
    crate::list_box::ListBox,
    crate::list_box_item::ListBoxItem,
    // --- list view (WinUI, docs/porting/winui-calculator-gaps.md, LV-1) ---
    crate::list_view::ListViewBase,
    crate::list_view::ListView,
    crate::list_view::ListViewBaseItem,
    crate::list_view::ListViewItem,
    crate::list_view::ItemsStackPanel,
    // --- grid view (WinUI, docs/porting/winui-calculator-gaps.md, LV-2) ---
    crate::list_view::GridView,
    crate::list_view::GridViewItem,
    crate::list_view::ItemsWrapGrid,
    crate::platform::MacOSProperties,
    crate::masked_text_box::MaskedTextBox,
    crate::menu::Menu,
    crate::menu_base::MenuBase,
    crate::menu_item::MenuItem,
    crate::native_dock::NativeDock,
    crate::native_menu::NativeMenu,
    crate::native_menu_bar::NativeMenuBar,
    crate::native_menu_bar_presenter::NativeMenuBarPresenter,
    crate::native_menu_item::NativeMenuItem,
    crate::native_menu_item_base::NativeMenuItemBase,
    crate::native_menu_bar_presenter::NativeMenuItemPresenter,
    crate::native_menu_item_separator::NativeMenuItemSeparator,
    crate::navigation_view::NavigationView,
    crate::navigation_view_item::NavigationViewItem,
    crate::navigation_view_item::NavigationViewItemBase,
    crate::navigation_view_item::NavigationViewItemHeader,
    crate::navigation_view_item::NavigationViewItemSeparator,
    crate::number_box::NumberBox,
    crate::panel::Panel,
    crate::path_icon::PathIcon,
    crate::icon_source::PathIconSource,
    crate::platform::PlatformFeedback,
    crate::grid_splitter::PreviewAdorner,
    crate::progress_bar::ProgressBar,
    crate::progress_bar::ProgressBarTemplateSettings,
    crate::progress_ring::ProgressRing,
    crate::radio_button::RadioButton,
    crate::radio_buttons::RadioButtons,
    crate::rating_control::RatingControl,
    crate::person_picture::PersonPicture,
    crate::contact::Contact,
    crate::pager_control::PagerControl,
    crate::rating_item_info::RatingItemFontInfo,
    crate::rating_item_info::RatingItemImageInfo,
    crate::rating_item_info::RatingItemInfo,
    crate::relative_panel::RelativePanel,
    crate::repeat_button::RepeatButton,
    crate::row_definition::RowDefinition,
    crate::scroll_viewer::ScrollViewer,
    crate::selectable_text_block::SelectableTextBlock,
    crate::separator::Separator,
    crate::slider::Slider,
    crate::spinner::Spinner,
    crate::split_button::SplitButton,
    crate::stack_panel::StackPanel,
    crate::symbol_icon::SymbolIcon,
    crate::icon_source::SymbolIconSource,
    crate::tab_control::TabControl,
    crate::tab_item::TabItem,
    crate::text_block::TextBlock,
    crate::rich_text_block::RichTextBlock,
    crate::rich_text_block_overflow::RichTextBlockOverflow,
    crate::automation::peers::RichTextBlockAutomationPeer,
    crate::rich_edit_box::RichEditBox,
    crate::rich_edit_box_text_presenter::RichEditBoxTextPresenter,
    crate::automation::peers::RichEditBoxAutomationPeer,
    crate::automation::peers::RichEditBoxTextPresenterAutomationPeer,
    crate::automation::peers::HyperlinkAutomationPeer,
    crate::text_box::TextBox,
    crate::tick_bar::TickBar,
    crate::split_button::ToggleSplitButton,
    crate::tool_tip::ToolTip,
    crate::top_level::TopLevel,
    crate::top_level_host::TopLevelHost,
    crate::top_level_host_peers::TopLevelHostAutomationPeer,
    crate::tray_icon::TrayIcon,
    crate::tree_view::TreeView,
    crate::tree_view_item::TreeViewItem,
    crate::user_control::UserControl,
    crate::viewbox::Viewbox,
    crate::viewbox::ViewboxContainer,
    crate::virtualizing_carousel_panel::VirtualizingCarouselPanel,
    crate::virtualizing_panel::VirtualizingPanel,
    crate::virtualizing_stack_panel::VirtualizingStackPanel,
    crate::window::Window,
    crate::window_base::WindowBase,
    crate::wrap_panel::WrapPanel,
    // SparkUI.Controls.Chrome
    crate::chrome::ResizeGripLayer,
    crate::chrome::WindowDecorationProperties,
    crate::chrome::WindowDrawnDecorations,
    crate::chrome::WindowDrawnDecorationsContent,
    // SparkUI.Controls.Documents
    crate::documents::Bold,
    crate::documents::Block,
    crate::documents::Paragraph,
    crate::documents::Hyperlink,
    crate::documents::Inline,
    crate::documents::InlineUIContainer,
    crate::documents::Italic,
    crate::documents::LineBreak,
    crate::documents::Run,
    crate::documents::Span,
    crate::documents::TextElement,
    crate::documents::TextHighlighter,
    crate::documents::Typography,
    crate::documents::Underline,
    // SparkUI.Controls.Embedding
    crate::embedding::EmbeddableControlRoot,
    // SparkUI.Navigation
    crate::navigation::PageStackEntry,
    // SparkUI.Controls.Notifications
    crate::notifications::ReversibleStackPanel,
    // SparkUI.Controls.Presenters
    crate::presenters::ContentPresenter,
    crate::presenters::ItemsPresenter,
    crate::presenters::panel_container_generator::PanelContainerGenerator,
    crate::presenters::ScrollContentPresenter,
    crate::presenters::TextPresenter,
    // SparkUI.Controls.Primitives
    crate::primitives::AccessText,
    crate::primitives::AdornerLayer,
    crate::flyouts::FlyoutBase,
    crate::primitives::HeaderedContentControl,
    crate::primitives::HeaderedItemsControl,
    crate::primitives::HeaderedSelectingItemsControl,
    crate::primitives::InfoBadgeTemplateSettings,
    crate::primitives::TitleBarTemplateSettings,
    crate::primitives::InfoBarPanel,
    crate::primitives::InfoBarTemplateSettings,
    crate::primitives::PersonPictureTemplateSettings,
    crate::primitives::PagerControlTemplateSettings,
    crate::primitives::LightDismissOverlayLayer,
    crate::primitives::NavigationViewTemplateSettings,
    crate::primitives::OverlayLayer,
    crate::primitives::OverlayPopupHost,
    crate::primitives::Popup,
    crate::flyouts::PopupFlyoutBase,
    crate::primitives::PopupOverlayLayer,
    crate::primitives::PopupRoot,
    crate::primitives::ProgressRingTemplateSettings,
    crate::primitives::RadioButtonsPanel,
    crate::primitives::RangeBase,
    crate::primitives::ScrollBar,
    crate::primitives::SelectingItemsControl,
    crate::primitives::TabStrip,
    crate::primitives::TabStripItem,
    crate::primitives::TemplatedControl,
    crate::primitives::TextSearch,
    crate::primitives::TextSelectorLayer,
    crate::primitives::Thumb,
    crate::primitives::ToggleButton,
    crate::primitives::Track,
    crate::primitives::UniformGrid,
    crate::primitives::VisualLayerManager,
    // SparkUI.Controls.Shapes
    crate::shapes::Arc,
    crate::shapes::Ellipse,
    crate::shapes::Line,
    crate::shapes::Path,
    crate::shapes::Polygon,
    crate::shapes::Polyline,
    crate::shapes::Rectangle,
    crate::SelectionIndicator,
    crate::shapes::Sector,
    crate::shapes::Shape,
    // SparkUI.Controls.Utils
    crate::utils::BindingEvaluator,
    // --- numeric ---
    crate::numeric_up_down::NumericUpDown,
    // --- splitview ---
    crate::split_view::SplitView,
    crate::split_view::SplitViewTemplateSettings,
    // --- misc-controls ---
    crate::input_pane_aware_decorator::InputPaneAwareDecorator,
    crate::theme_variant_scope::ThemeVariantScope,
    crate::toggle_switch::ToggleSwitch,
    crate::transitioning_content_control::TransitioningContentControl,
    // --- commandbar ---
    crate::command_bar::CommandBar,
    crate::command_bar::CommandBarButton,
    crate::command_bar::CommandBarSeparator,
    crate::command_bar::CommandBarToggleButton,
    // --- autocomplete ---
    // --- storage-misc ---
    crate::embedding::offscreen::OffscreenTopLevel,
    crate::native_control_host::NativeControlHost,
    crate::platform::X11Properties,
    crate::platform::Win32Properties,
    // --- flexpanel ---
    crate::flex_panel::Flex,
    crate::flex_panel::FlexPanel,
    // --- notifications ---
    crate::notifications::NotificationCard,
    crate::notifications::WindowNotificationManager,
    // --- pulltorefresh ---
    crate::pull_to_refresh::RefreshContainer,
    crate::pull_to_refresh::RefreshVisualizer,
    // SparkUI.Controls.PullToRefresh
    crate::pull_to_refresh::RefreshInfoProvider,
    crate::pull_to_refresh::ScrollablePullGestureRecognizer,
    // --- calendar ---
    // --- datetimepickers ---
    // SparkUI.Controls.Primitives
    // --- page-core ---
    crate::page::ContentPage,
    crate::page::NavigationPage,
    crate::page::Page,
    crate::page::PageNavigationHost,
    // --- page-multi ---
    crate::page::CarouselPage,
    crate::page::MultiPage,
    crate::page::SelectingMultiPage,
    crate::page::TabbedPage,
    // --- page-drawer ---
    crate::page::DrawerPage,
    // --- pipspager ---
    crate::pips_pager::PipsPager,
    // SparkUI.Controls.Primitives
    crate::pips_pager::PipsPagerTemplateSettings,
    // --- connected-animation ---
    // --- tableview ---
    crate::TableView,
    crate::TableViewCell,
    crate::TableViewColumn,
    crate::TableViewColumnHeader,
    crate::TableViewRow,
    // SparkUI.Controls.Presenters
    crate::presenters::TableViewCellsPresenter,
    crate::presenters::TableViewColumnHeadersPresenter,
    // --- textselection ---
    // SparkUI.Controls.Primitives
    crate::primitives::TextSelectionHandle,
    crate::primitives::TextSelectionHandleCanvas,
    // --- swipe (WinUI, docs/porting/winui-calculator-gaps.md, SW-1) ---
    crate::swipe_control::SwipeControl,
    crate::swipe_control::SwipeItems,
    crate::swipe_control::SwipeItem,
    // --- visualstates (WinUI, docs/porting/winui-calculator-gaps.md) ---
    crate::visual_state::VisualStateManager,
    crate::visual_state::VisualStateGroup,
    crate::visual_state::VisualState,
    crate::visual_state::VisualTransition,
    crate::visual_state::StateTriggerBase,
    crate::visual_state::StateTrigger,
    crate::visual_state::AdaptiveTrigger,
    // --- storyboards (WinUI, docs/porting/winui-calculator-gaps.md, section 5.8) ---
    // SparkUI.Animation
    crate::animation::Timeline,
    crate::animation::Storyboard,
    crate::animation::DoubleAnimation,
    crate::animation::ColorAnimation,
    crate::animation::PointAnimation,
    crate::animation::EasingFunctionBase,
    crate::animation::BackEase,
    crate::animation::BounceEase,
    crate::animation::CircleEase,
    crate::animation::CubicEase,
    crate::animation::ElasticEase,
    crate::animation::ExponentialEase,
    crate::animation::PowerEase,
    crate::animation::QuadraticEase,
    crate::animation::QuarticEase,
    crate::animation::QuinticEase,
    crate::animation::SineEase,
    crate::animation::DoubleKeyFrame,
    crate::animation::DiscreteDoubleKeyFrame,
    crate::animation::LinearDoubleKeyFrame,
    crate::animation::SplineDoubleKeyFrame,
    crate::animation::EasingDoubleKeyFrame,
    crate::animation::DoubleAnimationUsingKeyFrames,
    crate::animation::ColorKeyFrame,
    crate::animation::DiscreteColorKeyFrame,
    crate::animation::LinearColorKeyFrame,
    crate::animation::SplineColorKeyFrame,
    crate::animation::EasingColorKeyFrame,
    crate::animation::ColorAnimationUsingKeyFrames,
    crate::animation::PointKeyFrame,
    crate::animation::DiscretePointKeyFrame,
    crate::animation::LinearPointKeyFrame,
    crate::animation::SplinePointKeyFrame,
    crate::animation::EasingPointKeyFrame,
    crate::animation::PointAnimationUsingKeyFrames,
    crate::animation::ObjectKeyFrame,
    crate::animation::DiscreteObjectKeyFrame,
    crate::animation::ObjectAnimationUsingKeyFrames,
    // --- x:Bind phasing (WinUI, docs/porting/x-bind.md) ---
    // SparkUI.Controls.Templates
    crate::templates::XamlBindingHelper,
    // --- leftovers ---
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_types_of_this_crate_are_found_by_namespace_and_name() {
        register_types();
        register_types();

        let find = |namespace, name| {
            TypeInfo::find(namespace, name).unwrap_or_else(|| panic!("{namespace}.{name}"))
        };
        assert!(std::ptr::eq(
            find("SparkUI.Controls", "Border"),
            crate::Border::TYPE
        ));
        assert!(std::ptr::eq(
            find("SparkUI.Controls", "Control"),
            crate::Control::TYPE
        ));
        assert!(std::ptr::eq(
            find("SparkUI.Controls.Shapes", "Rectangle"),
            crate::shapes::Rectangle::TYPE
        ));
        assert!(std::ptr::eq(
            find("SparkUI.Controls.Primitives", "TemplatedControl"),
            crate::primitives::TemplatedControl::TYPE
        ));
        assert_eq!(crate::Border::TYPE.full_name(), "SparkUI.Controls.Border");
        // A file whose namespace differs from the one of its directory.
        assert_eq!(
            crate::flyouts::FlyoutBase::TYPE.full_name(),
            "SparkUI.Controls.Primitives.FlyoutBase"
        );
        assert_eq!(
            crate::flyouts::Flyout::TYPE.full_name(),
            "SparkUI.Controls.Flyout"
        );
        assert_eq!(
            crate::platform::PlatformFeedback::TYPE.full_name(),
            "SparkUI.Controls.PlatformFeedback"
        );
        // Static types are found by name, and so are their properties, before any use.
        assert!(std::ptr::eq(
            find("SparkUI.Controls", "HotKeyManager"),
            crate::HotKeyManager::TYPE
        ));
        assert!(std::ptr::eq(
            find("SparkUI.Controls", "ToolTip"),
            crate::tool_tip::ToolTip::TYPE
        ));
        // The types of the crates this crate is built on are registered too.
        assert!(TypeInfo::find("SparkUI", "Visual").is_some());

        let assembly = MarkupAssembly::find("SparkUI.Controls").unwrap();
        assert!(std::ptr::eq(
            MarkupAssembly::of_module(crate::Border::TYPE.module_path()).unwrap(),
            assembly
        ));
        assert!(assembly
            .xmlns_definitions
            .iter()
            .any(|d| d.namespace == "SparkUI.Controls.Primitives"));
    }

    #[test]
    fn every_type_of_this_crate_has_a_namespace_and_a_handle() {
        register_types();

        for type_ in TYPES {
            assert!(
                type_.namespace().starts_with("SparkUI"),
                "{type_} has no namespace"
            );
            if let Some(handle) = type_.handle() {
                let (found, nullable) = TypeInfo::find_by_handle(handle).unwrap();
                assert!(std::ptr::eq(found, *type_) && !nullable, "{type_}");
            }
        }
    }
}
