use crate::data_transfer_item_to_spk_clipboard_data_item_wrapper::DataTransferItemToSpkClipboardDataItemWrapper;
use crate::interop::*;
use spark_ui_base::input::IDataTransfer;
use spark_ui_microcom::{ComPtr, HResult};
use std::cell::RefCell;
use std::rc::Rc;

/// Exposes a data transfer to native code as a clipboard data source. The
/// data transfer is disposed when native code releases the source.
pub(crate) struct DataTransferToSpkClipboardDataSourceWrapper {
    data_transfer: RefCell<Option<Rc<dyn IDataTransfer>>>,
    items: RefCell<Option<Vec<ComPtr<ISpkClipboardDataItem>>>>,
}

impl DataTransferToSpkClipboardDataSourceWrapper {
    pub(crate) fn new(data_transfer: Rc<dyn IDataTransfer>) -> Self {
        Self {
            data_transfer: RefCell::new(Some(data_transfer)),
            items: RefCell::new(None),
        }
    }

    fn data_transfer(&self) -> Rc<dyn IDataTransfer> {
        match self.data_transfer.borrow().clone() {
            Some(data_transfer) => data_transfer,
            None => panic!(
                "Cannot access a disposed object: DataTransferToSpkClipboardDataSourceWrapper"
            ),
        }
    }

    fn items(&self) -> Vec<ComPtr<ISpkClipboardDataItem>> {
        if let Some(items) = self.items.borrow().as_ref() {
            return items.clone();
        }

        let items: Vec<ComPtr<ISpkClipboardDataItem>> = self
            .data_transfer()
            .items()
            .iter()
            .map(|item| {
                ISpkClipboardDataItem::from_impl(
                    DataTransferItemToSpkClipboardDataItemWrapper::new(item.clone()),
                )
            })
            .collect();
        *self.items.borrow_mut() = Some(items.clone());
        if items.is_empty() {
            self.destroyed();
        }

        items
    }

    fn destroyed(&self) {
        let data_transfer = self.data_transfer.borrow_mut().take();
        if let Some(data_transfer) = data_transfer {
            data_transfer.dispose();
        }
    }
}

impl Drop for DataTransferToSpkClipboardDataSourceWrapper {
    fn drop(&mut self) {
        self.destroyed();
    }
}

impl ISpkClipboardDataSourceImpl for DataTransferToSpkClipboardDataSourceWrapper {
    fn get_item_count(&self) -> i32 {
        crate::callback_base::guard(0, || self.items().len() as i32)
    }

    fn get_item(&self, index: i32) -> Result<Option<ComPtr<ISpkClipboardDataItem>>, HResult> {
        crate::callback_base::guard(Err(HResult::FAIL), || {
            match self.items().get(index as usize) {
                Some(item) if index >= 0 => Ok(Some(item.clone())),
                _ => panic!("Index was outside the bounds of the array."),
            }
        })
    }
}
