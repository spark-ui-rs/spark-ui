//! `TreeDataGridColumns.cs`: the declarative columns of a grid (`ColumnDefinitions`), a notifying
//! list.

use crate::TreeDataGridColumn;
use spark_ui_base::collections::SparkList;
use std::ops::Deref;
use std::rc::Rc;

/// The declarative columns of a grid (`TreeDataGridColumns`, a list of [`TreeDataGridColumn`]s).
#[derive(Clone, PartialEq)]
pub struct TreeDataGridColumns(SparkList<Rc<dyn TreeDataGridColumn>>);

impl TreeDataGridColumns {
    pub fn new() -> Self {
        Self(SparkList::new())
    }

    /// The list.
    pub fn list(&self) -> &SparkList<Rc<dyn TreeDataGridColumn>> {
        &self.0
    }

    /// Adds a column of any declarative column type.
    pub fn add_column(&self, column: Rc<impl TreeDataGridColumn>) {
        self.0.add(column as Rc<dyn TreeDataGridColumn>);
    }
}

impl Default for TreeDataGridColumns {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for TreeDataGridColumns {
    type Target = SparkList<Rc<dyn TreeDataGridColumn>>;

    fn deref(&self) -> &SparkList<Rc<dyn TreeDataGridColumn>> {
        &self.0
    }
}
