/// Defines a specific component in the RGB color model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum RgbComponent {
    /// The Alpha component.
    ///
    /// Also see: [`Color::a`](spark_ui_base::media::Color::a)
    Alpha = 0,

    /// The Red component.
    ///
    /// Also see: [`Color::r`](spark_ui_base::media::Color::r)
    Red = 1,

    /// The Green component.
    ///
    /// Also see: [`Color::g`](spark_ui_base::media::Color::g)
    Green = 2,

    /// The Blue component.
    ///
    /// Also see: [`Color::b`](spark_ui_base::media::Color::b)
    Blue = 3,
}
