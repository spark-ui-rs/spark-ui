use crate::{Border, ControlImpl, Decorator, TopLevel, WindowTransparencyLevel};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::{LayoutHelper, Layoutable, LayoutableImpl};
use spark_ui_base::media::{ExperimentalAcrylicMaterial, ImmutableExperimentalAcrylicMaterial};
use spark_ui_base::reactive::{ObservableExt, Subscription};
use spark_ui_base::rendering::composition::{
    CompositionDrawListVisual, CompositionExperimentalAcrylicVisual, Compositor,
};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_property, CornerRadius, Nullable, Ref,
    Size, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty, Visual, VisualImpl,
    VisualImplExt, VisualTreeAttachmentEventArgs,
};
use spark_ui_base::{
    SparkObject, SparkObjectExtensions, SparkObjectImplExt, SparkPropertyChangedEventArgs,
};
use std::cell::RefCell;
use std::rc::Rc;

/// A control which decorates a child with a border and an acrylic material
/// background.
///
/// The material is drawn by the composition visual of the border, an
/// acrylic visual that receives the material and the corner radius; the
/// platform transparency compensation of the material follows the
/// transparency level of the top level the border is in.
#[repr(C)]
pub struct ExperimentalAcrylicBorder {
    base: Decorator,
    subscription: RefCell<Option<Subscription>>,
    material_subscription: RefCell<Option<Subscription>>,
}

spark_class!(ExperimentalAcrylicBorder: Decorator);
spark_ui_base::spark_class_info!(ExperimentalAcrylicBorder {
    new: ExperimentalAcrylicBorder::new
});
spark_impl_classes!(ExperimentalAcrylicBorder: StyledElementImpl, InteractiveImpl, InputElementImpl, ControlImpl);

impl SparkObjectImpl for ExperimentalAcrylicBorder {
    fn on_property_changed(this: &Self, change: &SparkPropertyChangedEventArgs<'_>) {
        if change.property() == Self::material_property().as_property() {
            this.update_material_subscription();
        }
        if change.property() == Self::corner_radius_property().as_property() {
            this.sync_material(this.composition_visual());
        }
        Self::parent_on_property_changed(this, change);
    }
}

impl VisualImpl for ExperimentalAcrylicBorder {
    fn on_attached_to_visual_tree(this: &Self, e: &VisualTreeAttachmentEventArgs) {
        Self::parent_on_attached_to_visual_tree(this, e);

        let tl = TopLevel::get_top_level(Some(this));
        if let Some(tl) = tl {
            // The subscription lives in the border, which the top level
            // holds: the handler refers to both weakly.
            let weak_tl = tl.downgrade();
            let weak_this = this.to_ref().downgrade();
            let object: &SparkObject = &tl;
            let subscription = SparkObjectExtensions::get_observable(
                object,
                TopLevel::actual_transparency_level_property(),
            )
            .subscribe_fn_guard(move |x| {
                let (Some(tl), Some(this)) = (weak_tl.upgrade(), weak_this.upgrade()) else {
                    return;
                };
                let (Some(platform_impl), Some(material)) = (tl.platform_impl(), this.material())
                else {
                    return;
                };
                if x == WindowTransparencyLevel::transparent()
                    || x == WindowTransparencyLevel::none()
                {
                    material.set_platform_transparency_compensation_level(
                        platform_impl
                            .acrylic_compensation_levels()
                            .transparent_level(),
                    );
                } else if x == WindowTransparencyLevel::blur() {
                    material.set_platform_transparency_compensation_level(
                        platform_impl.acrylic_compensation_levels().blur_level(),
                    );
                } else if x == WindowTransparencyLevel::acrylic_blur() {
                    material.set_platform_transparency_compensation_level(
                        platform_impl
                            .acrylic_compensation_levels()
                            .acrylic_blur_level(),
                    );
                }
            });
            *this.subscription.borrow_mut() = Some(subscription);
        } else if let Some(material) = this.material() {
            material.set_platform_transparency_compensation_level(1.0);
        }

        this.update_material_subscription();
    }

    fn on_detached_from_visual_tree(this: &Self, e: &VisualTreeAttachmentEventArgs) {
        Self::parent_on_detached_from_visual_tree(this, e);
        this.update_material_subscription();
        drop(this.subscription.take());
    }

    /// The material is drawn by the composition visual, not by a recorded drawing: the border
    /// has its composition visual from the moment it is in a tree.
    fn requires_composition_visual(_this: &Self) -> bool {
        true
    }

    fn create_composition_visual(
        this: &Self,
        compositor: &Rc<Compositor>,
    ) -> CompositionDrawListVisual {
        let v = CompositionExperimentalAcrylicVisual::new(compositor, this);
        this.sync_material(Some(v.as_draw_list_visual().clone()));

        v.as_draw_list_visual().clone()
    }
}

impl LayoutableImpl for ExperimentalAcrylicBorder {
    /// Measures the control.
    fn measure_override(this: &Self, available_size: Size) -> Size {
        let child = this.child();
        LayoutHelper::measure_child(
            child.as_deref().map(|c| -> &Layoutable { c }),
            available_size,
            this.padding(),
        )
    }

    /// Arranges the control's child.
    fn arrange_override(this: &Self, final_size: Size) -> Size {
        let child = this.child();
        LayoutHelper::arrange_child(
            child.as_deref().map(|c| -> &Layoutable { c }),
            final_size,
            this.padding(),
        )
    }
}

spark_ui_base::spark_properties! { impl ExperimentalAcrylicBorder {
    spark_property!(
        /// Defines the `CornerRadius` property.
        pub fn corner_radius_property() -> StyledProperty<CornerRadius> {
            Border::corner_radius_property().add_owner::<ExperimentalAcrylicBorder>()
        }
    );

    spark_property!(
        /// Defines the `Material` property.
        pub fn material_property() -> StyledProperty<Option<Ref<ExperimentalAcrylicMaterial>>> {
            SparkProperty::register::<ExperimentalAcrylicBorder, _>("Material", None)
        }
    );
} }

impl ExperimentalAcrylicBorder {
    fn static_constructor() {
        Visual::affects_render::<ExperimentalAcrylicBorder>(&[
            Self::material_property().as_property(),
            Self::corner_radius_property().as_property(),
        ]);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Decorator::construct(),
            subscription: RefCell::new(None),
            material_subscription: RefCell::new(None),
        }
    }

    fn update_material_subscription(&self) {
        let material_subscription = self.material_subscription.borrow_mut().take();
        if let Some(material_subscription) = material_subscription {
            material_subscription.dispose();
        }
        let Some(composition_visual) = self.composition_visual() else {
            return;
        };
        let Some(material) = self.material() else {
            return;
        };
        let weak = self.to_ref().downgrade();
        let material_subscription = material.property_changed(move |_| {
            if let Some(this) = weak.upgrade() {
                this.update_material_subscription();
            }
        });
        *self.material_subscription.borrow_mut() = Some(Subscription::new(material_subscription));
        self.sync_material(Some(composition_visual));
    }

    fn sync_material(&self, visual: Option<CompositionDrawListVisual>) {
        if let Some(v) =
            visual.and_then(|visual| CompositionExperimentalAcrylicVisual::from_visual(&visual))
        {
            v.set_corner_radius(self.corner_radius());
            let material = self
                .material()
                .and_then(|material| {
                    material
                        .to_immutable()
                        .as_any()
                        .downcast_ref::<ImmutableExperimentalAcrylicMaterial>()
                        .copied()
                })
                .unwrap_or_default();
            v.set_material(material);
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets the radius of the border rounded corners.
    pub fn corner_radius(&self) -> CornerRadius {
        self.get_value(Self::corner_radius_property())
    }

    /// Sets the radius of the border rounded corners.
    pub fn set_corner_radius(&self, value: CornerRadius) {
        self.set_value(Self::corner_radius_property(), value)
    }

    /// Gets the material used to paint the background of the border.
    pub fn material(&self) -> Option<Ref<ExperimentalAcrylicMaterial>> {
        self.get_value(Self::material_property())
    }

    /// Sets the material used to paint the background of the border.
    pub fn set_material(&self, value: impl Into<Nullable<ExperimentalAcrylicMaterial>>) {
        self.set_value(Self::material_property(), value.into().0)
    }
}
