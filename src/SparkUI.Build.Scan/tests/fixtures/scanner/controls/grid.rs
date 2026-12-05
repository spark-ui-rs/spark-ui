use spark_ui_base::*;

pub struct Grid {
    base: Control,
}

spark_class! {
    Grid: Control, virtuals GridImpl: spark_ui_base::ControlImpl {
        /// Arranges the cells.
        fn arrange_cells(this, size: Size) -> Size;
    }
}

spark_properties! {
    impl Grid {
        pub fn row_property() -> AttachedProperty<i32> {
            SparkProperty::register_attached::<Grid, Control, _>("Row", 0)
        }
    }
}

pub struct Layout;

spark_static_type!(Layout);

spark_properties! { impl Layout, fn register_layout {
    pub fn spacing_property() -> AttachedProperty<f64> {
        let property = SparkProperty::register_attached_with::<Layout, Grid, _>("Spacing", options());
        property.set_assign_binding(true);
        property
    }

    pub fn odd_property() -> AttachedProperty<f64> {
        build_property()
    }

    pub fn wrong_property() -> Rc<Something> {
        make()
    }
} }
