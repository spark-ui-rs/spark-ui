//! The designer's visual language is separate from the document's application theme.
//!
//! Hosts can reuse these styles on their own chrome by adding the `designer-chrome`
//! class to a container. The styles never target the preview subtree and all resource
//! keys are prefixed with `Designer`, so an application's controls retain their theme.
use spark_ui_base::styling::IStyle;
use spark_ui_markup_xaml::FromXamlObject;
use spark_ui_markup_xaml_loader::SparkRuntimeXamlLoader;
use std::rc::Rc;

/// Give an editor-owned menu host local native theme aliases. Installing these on
/// the button (for flyouts) or ContextMenu also covers native submenu popups while
/// keeping the application's preview resources and control themes independent.
pub(crate) fn apply_designer_menu_resources(
    host: &spark_ui_controls::Control,
    palette: &spark_ui_controls::Control,
) {
    use spark_ui_base::controls::ResourceDictionary;
    use spark_ui_base::metadata::from_markup_value;
    use spark_ui_base::Ref;

    let Some(value) = palette.try_find_resource(&"DesignerMenuResources".into(), None) else {
        return;
    };
    let Some(resources) = from_markup_value::<Ref<ResourceDictionary>>(&value) else {
        return;
    };
    for key in resources.keys() {
        host.resources().set(key.clone(), resources.get(&key));
    }
}

/// Load the reusable, scoped designer chrome styles and semantic color resources.
///
/// Add the returned style to the host's styles collection and mark only its tool
/// containers with `designer-chrome`. This supplements the host's control theme.
pub fn designer_chrome_style() -> Result<Rc<dyn IStyle>, String> {
    SparkRuntimeXamlLoader::register();
    spark_ui_markup_xaml::register_types();
    spark_ui_controls_treedatagrid::register_types();
    let loaded =
        SparkRuntimeXamlLoader::load(include_str!("DesignerChrome.xaml"), None, None, None, false)
            .map_err(|error| error.to_string())?;
    Rc::<dyn IStyle>::from_xaml_object(&loaded)
        .ok_or_else(|| "Designer chrome did not load a style collection".to_owned())
}
