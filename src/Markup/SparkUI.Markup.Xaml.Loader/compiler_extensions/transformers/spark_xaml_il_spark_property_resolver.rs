//! Port of `CompilerExtensions/Transformers/SparkXamlIlSparkPropertyResolver.cs`.

use std::rc::Rc;

use xamlx::ast::{IXamlAstNode, XamlAstClrProperty, XamlAstNodeExtensions};
use xamlx::exceptions::XamlResult;
use xamlx::transform::{AstTransformationContext, IXamlAstTransformer};

use super::SparkXamlIlWellKnownTypesExtensions;
use crate::compiler_extensions::XamlIlSparkProperty;

/// Turns a CLR property whose declaring type has a `<Name>Property` field into a
/// [`XamlIlSparkProperty`] (a CLR property that also knows its registered property and gets the
/// binding-aware setters).
pub struct SparkXamlIlSparkPropertyResolver;

impl IXamlAstTransformer for SparkXamlIlSparkPropertyResolver {
    fn transform(
        &self,
        context: &AstTransformationContext,
        node: Rc<dyn IXamlAstNode>,
    ) -> XamlResult<Rc<dyn IXamlAstNode>> {
        if let Some(prop) = node.cast::<XamlAstClrProperty>() {
            let n = format!("{}Property", prop.name());
            let field = prop
                .declaring_type()
                .fields()
                .into_iter()
                .find(|f| f.name() == n);
            if let Some(field) = field {
                return Ok(XamlIlSparkProperty::new(
                    &prop,
                    field,
                    &context.try_get_spark_types()?,
                )?);
            }
        }
        Ok(node)
    }
}
