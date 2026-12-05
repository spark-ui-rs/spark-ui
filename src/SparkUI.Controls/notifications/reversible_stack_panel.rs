use crate::{ControlImpl, PanelImpl, StackPanel, StackPanelImpl};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::{
    HorizontalAlignment, LayoutExtensions, Layoutable, LayoutableImpl, Orientation,
    VerticalAlignment,
};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_property, Rect, Ref, Size, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty, VisualImpl,
};

/// Implements a panel which lays out its children horizontally or vertically
/// and can reverse the order of its children.
#[repr(C)]
pub struct ReversibleStackPanel {
    base: StackPanel,
}

spark_class!(ReversibleStackPanel: StackPanel);
spark_ui_base::spark_class_info!(ReversibleStackPanel {
    new: ReversibleStackPanel::new
});
spark_impl_classes!(
    ReversibleStackPanel: StyledElementImpl,
    VisualImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    PanelImpl,
    StackPanelImpl
);

spark_ui_base::spark_impl_classes!(ReversibleStackPanel: SparkObjectImpl);

// States what it overrides: the class keeps the measure of its base class, and with it
// the hold of that measure (section 9.57 of `docs/porting/desktop-performance.md`).
spark_ui_base::spark_overrides! {
    impl LayoutableImpl for ReversibleStackPanel {
        fn arrange_override(this: &Self, final_size: Size) -> Size {
            let orientation = this.orientation();
            let spacing = this.spacing();
            let final_rect = Rect::from_size(final_size);
            let mut pos = 0.0;

            let children = this.children().snapshot();
            let reverse_order = this.reverse_order();

            for index in 0..children.len() {
                let child = &children[if reverse_order { children.len() - 1 - index } else { index }];

                if !child.is_visible() {
                    continue;
                }

                let child_width = child.desired_size().width;
                let child_height = child.desired_size().height;

                if orientation == Orientation::Vertical {
                    let rect = LayoutExtensions::align(
                        Rect::new(0.0, pos, child_width, child_height),
                        final_rect,
                        child.horizontal_alignment(),
                        VerticalAlignment::Top,
                    );
                    this.arrange_child(child, rect, final_size, orientation);
                    pos += child_height + spacing;
                } else {
                    let rect = LayoutExtensions::align(
                        Rect::new(pos, 0.0, child_width, child_height),
                        final_rect,
                        HorizontalAlignment::Left,
                        child.vertical_alignment(),
                    );
                    this.arrange_child(child, rect, final_size, orientation);
                    pos += child_width + spacing;
                }
            }

            final_size
        }
    }
}

spark_ui_base::spark_properties! { impl ReversibleStackPanel {
    spark_property!(
        /// Defines the `ReverseOrder` property.
        pub fn reverse_order_property() -> StyledProperty<bool> {
            SparkProperty::register::<ReversibleStackPanel, _>("ReverseOrder", false)
        }
    );
} }

impl ReversibleStackPanel {
    fn static_constructor() {
        Layoutable::affects_arrange::<ReversibleStackPanel>(&[
            Self::reverse_order_property().as_property()
        ]);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StackPanel::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Whether the order of the children is reversed when they are arranged.
    pub fn reverse_order(&self) -> bool {
        self.get_value(Self::reverse_order_property())
    }

    pub fn set_reverse_order(&self, value: bool) {
        self.set_value(Self::reverse_order_property(), value)
    }
}
