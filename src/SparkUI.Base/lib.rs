//! spark-ui base library: the object model, property system, layout, input,
//! media and rendering contracts shared by every other spark-ui crate.

#[doc(hidden)]
pub use spark_ui_ident_macros::spark_idents as __paste;

pub mod animation;
pub mod collections;
pub mod controls;
pub mod data;
pub mod diagnostics;
#[doc(hidden)]
pub use spark_ui_system::__spark_thread_local_table;
/// Thread-local variables for every target (`spark_ui_system::spark_thread_local`): the module and
/// the macro, at the paths they had when they were defined here.
pub use spark_ui_system::spark_thread_local;
pub mod input;
pub mod interactivity;
pub mod layout;
pub mod logging;
pub mod logical_tree;
pub mod media;
pub mod metadata;
pub mod numerics;
pub mod platform;
pub mod reactive;
pub mod rendering;
pub mod styling;
pub mod threading;
pub mod utilities;
pub mod visual_tree;

#[doc(hidden)]
pub mod property_store;

mod class_binding_manager;
mod combined_geometry;
mod corner_radius;
mod direct_property;
mod element_ref;
mod i_data_context_provider;
mod i_named;
mod i_support_initialize;
mod markup_types;
mod matrix;
mod pixel_point;
mod pixel_rect;
mod pixel_size;
mod pixel_vector;
mod point;
mod property_change_handler;
mod rect;
mod register_types;
mod relative_point;
mod relative_rect;
mod relative_scalar;
mod render_target_corrupted_exception;
mod render_target_not_ready_exception;
mod rotate_3d_transform;
mod rounded_rect;
mod rust_paths;
mod size;
mod spark_internal_exception;
mod spark_locator;
mod spark_object;
mod spark_object_extensions;
mod spark_property;
mod spark_property_changed_event_args;
mod spark_property_metadata;
mod spark_property_registry;
mod styled_element;
mod styled_element_extensions;
mod styled_property;
mod styled_value;
mod thickness;
mod type_system;
mod vector;
mod vector3d;
mod visual;
mod visual_tree_attachment_event_args;

pub use class_binding_manager::ClassBindingManager;
pub use corner_radius::CornerRadius;
pub use direct_property::{DirectProperty, DirectPropertyBase};
pub use element_ref::ElementRef;
pub use i_data_context_provider::IDataContextProvider;
pub use i_named::INamed;
pub use i_support_initialize::{ISupportInitialize, InitializationError};
pub use matrix::{Matrix, MatrixDecomposed};
pub use metadata::IServiceProvider;
pub use pixel_point::PixelPoint;
pub use pixel_rect::PixelRect;
pub use pixel_size::PixelSize;
pub use pixel_vector::PixelVector;
pub use point::Point;
pub use property_change_handler::PropertyChangeHandler;
pub use rect::Rect;
pub use register_types::register_types;
#[cfg(feature = "testing")]
#[doc(hidden)]
pub use register_types::registered_type_list;
pub use relative_point::{RelativePoint, RelativeUnit};
pub use relative_rect::RelativeRect;
pub use relative_scalar::RelativeScalar;
pub use render_target_corrupted_exception::RenderTargetCorruptedError;
#[allow(deprecated)]
pub use render_target_corrupted_exception::RenderTargetCorruptedException;
pub use render_target_not_ready_exception::RenderTargetNotReadyError;
#[allow(deprecated)]
pub use render_target_not_ready_exception::RenderTargetNotReadyException;
pub use rounded_rect::RoundedRect;
pub use size::Size;
pub use spark_internal_exception::SparkInternalError;
#[allow(deprecated)]
pub use spark_internal_exception::SparkInternalException;
pub use spark_locator::{
    ISparkDependencyResolver, LocatorExtensions, RegistrationHelper, ServiceHandle, SparkLocator,
};
pub use spark_object::{SparkObject, SparkObjectImpl, SparkObjectImplExt, SparkObjectVTable};
pub use spark_object_extensions::{
    to_binding, ObjectPropertyChangedObservable, SparkObjectExtensions, TypedProperty,
};
pub use spark_property::{
    AnyValue, BoxedValue, DoNothingType, NotifyingCallback, PropertyChangedObservable,
    PropertyValue, SparkProperty, StyledPropertyOptions, UnsetValueType,
};
#[doc(hidden)]
pub use spark_property::{
    __NoPropertyValueType, __NoValueMarkup, __RegisterPropertyValueType, __RegisterValueMarkup,
    __ValueMarkupProbe,
};
pub use spark_property_changed_event_args::{
    OwnedSparkPropertyChangedEventArgs, SparkPropertyChangedEventArgs,
};
pub use spark_property_metadata::{
    CoerceValueCallback, DirectPropertyMetadata, SparkPropertyMetadata, StyledPropertyMetadata,
};
pub use spark_property_registry::{Registrable, SparkPropertyRegistry};
#[doc(no_inline)]
pub use spark_ui_system::{styled_enum, styled_value};
pub use spark_ui_system::{EnumValue, StyledValue};
#[doc(hidden)]
pub use spark_ui_system::{__styled_enum, __styled_enum_variant};
pub use styled_element::{
    StyledElement, StyledElementImpl, StyledElementImplExt, StyledElementVTable,
};
pub use styled_property::{AttachedProperty, StyledProperty};
pub use thickness::Thickness;
#[cfg(feature = "tagged-weak-references")]
pub use type_system::WEAK_REFERENCE_TAG;
pub use type_system::{
    __change_handler_layer, __forwards_to_parent, __parent_vtable_part, __register_class,
    __vtable_prefix,
};
pub use type_system::{
    cast_this, instantiate, parent_vtable, ChangeHandlerLayer, ClassDefaults, DefaultConstructible,
    InheritedReaction, InheritedReactions, IntoRef, Nullable, ObjectType, Ref, StaticType,
    Subclassable, TypeIdentity, TypeInfo, Upcast, WeakRef,
};
pub use vector::Vector;
pub use vector3d::Vector3D;
pub use visual::{
    ScalarTransition, Vector3Transition, Vector3TransitionComponents, Visual, VisualImpl,
    VisualImplExt, VisualVTable,
};
pub use visual_tree_attachment_event_args::VisualTreeAttachmentEventArgs;

#[cfg(test)]
mod flow_direction_tests;
#[cfg(test)]
mod spark_object_tests;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree_tests;
#[cfg(test)]
mod visual_render_tests;
