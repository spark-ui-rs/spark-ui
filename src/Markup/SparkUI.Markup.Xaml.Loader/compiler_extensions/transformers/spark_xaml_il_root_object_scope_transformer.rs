//! Port of `CompilerExtensions/Transformers/SparkXamlIlRootObjectScopeTransformer.cs`.

use std::rc::Rc;

use xamlx::ast::{
    IXamlAstManipulationNode, IXamlAstNode, IXamlLineInfo, XamlAstNode, XamlManipulationGroupNode,
};
use xamlx::exceptions::XamlResult;
use xamlx::transform::{AstTransformationContext, IXamlAstTransformer};
use xamlx::{xaml_ast_node_members, xaml_line_info_impl};

use super::{SparkXamlIlWellKnownTypes, SparkXamlIlWellKnownTypesExtensions};

/// Appends a [`HandleRootObjectScopeNode`] to the manipulation of the document's root object:
/// after the root has been populated its name scope is attached and completed.
pub struct SparkXamlIlRootObjectScope;

impl IXamlAstTransformer for SparkXamlIlRootObjectScope {
    fn transform(
        &self,
        context: &AstTransformationContext,
        node: Rc<dyn IXamlAstNode>,
    ) -> XamlResult<Rc<dyn IXamlAstNode>> {
        if !context.has_parent_nodes() {
            if let Some(mnode) = node.as_value_with_manipulation_node() {
                let mut children: Vec<Rc<dyn IXamlAstManipulationNode>> = Vec::new();
                // Upstream assumes the root always has a manipulation (`mnode.Manipulation!`).
                if let Some(manipulation) = mnode.manipulation() {
                    children.push(manipulation);
                }
                children.push(HandleRootObjectScopeNode::new(
                    &*node,
                    context.try_get_spark_types()?,
                ));
                *mnode.manipulation.borrow_mut() =
                    Some(XamlManipulationGroupNode::new(&*node, Some(children)));
            }
        }
        Ok(node)
    }
}

/// Attaches the document's name scope to the root object and completes the scope.
///
/// # What a back end has to do (upstream `SparkXamlIlRootObjectScope.Emitter`)
///
/// The emitter handles exactly this node type. Stack: the root object; it is consumed and
/// nothing is left. `scope` below is the name scope stored in the runtime context field named
/// `SparkXamlIlLanguage::CONTEXT_NAME_SCOPE_FIELD_NAME` (see
/// [`crate::compiler_extensions::SparkXamlIlContextNameScopeField`]):
///
/// 1. test whether the root object is a `StyledElement` (`isinst types.styled_element`);
/// 2. when it is, call the static method `types.name_scope_set_name_scope`:
///    `NameScope.SetNameScope(styledElement, scope)`;
/// 3. in both cases, call `types.i_name_scope_complete` on the scope: `scope.Complete()`.
///
/// That is `if (root is StyledElement s) NameScope.SetNameScope(s, context.SparkNameScope);
/// context.SparkNameScope.Complete();`.
pub struct HandleRootObjectScopeNode {
    base: XamlAstNode,
    pub types: Rc<SparkXamlIlWellKnownTypes>,
}

impl HandleRootObjectScopeNode {
    pub fn new(line_info: &dyn IXamlLineInfo, types: Rc<SparkXamlIlWellKnownTypes>) -> Rc<Self> {
        Rc::new(Self {
            base: XamlAstNode::new(line_info),
            types,
        })
    }
}

xaml_line_info_impl!(HandleRootObjectScopeNode, base);

impl IXamlAstNode for HandleRootObjectScopeNode {
    xaml_ast_node_members!("HandleRootObjectScopeNode", manipulation);
}

impl IXamlAstManipulationNode for HandleRootObjectScopeNode {}
