use spark_ui_base::spark_markup_type;
use fixture::media::{Dock, Thickness};
use fixture::Decorator;

pub struct Margin {
    pub thickness: Thickness,
    pub dock: Option<Dock>,
}

spark_markup_type!(struct Margin {
    handles: [Margin],
    properties: [
        Thickness: Thickness { get: |margin: &Margin| margin.thickness },
        Dock: Option<Dock> { get: |margin: &Margin| margin.dock },
        Owner: Option<spark_ui_base::Ref<Decorator>> { get: Margin::owner },
    ],
    static_properties: [
        Default: Thickness { get: fixture::Border::default_thickness, set: fixture::Border::set_default_thickness },
    ],
    fields: [PressedEvent: spark_ui_base::RoutedEvent<spark_ui_base::RoutedEventArgs> => fixture::Border::pressed_event],
});
