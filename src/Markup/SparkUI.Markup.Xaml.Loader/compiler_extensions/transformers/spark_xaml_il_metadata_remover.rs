//! Port of `CompilerExtensions/Transformers/SparkXamlIlMetadataRemover.cs`.

use std::rc::Rc;

use xamlx::ast::{IXamlAstNode, XamlAstNodeExtensions};
use xamlx::exceptions::XamlResult;
use xamlx::transform::{AstTransformationContext, IXamlAstTransformer};

use super::SparkXamlIlTargetTypeMetadataNode;

/// Replaces every target-type metadata node with the value it wraps.
pub struct SparkXamlIlMetadataRemover;

impl IXamlAstTransformer for SparkXamlIlMetadataRemover {
    fn transform(
        &self,
        _context: &AstTransformationContext,
        node: Rc<dyn IXamlAstNode>,
    ) -> XamlResult<Rc<dyn IXamlAstNode>> {
        let mut node = node;
        while let Some(target_type) = node.cast::<SparkXamlIlTargetTypeMetadataNode>() {
            node = target_type.value();
        }
        Ok(node)
    }
}
