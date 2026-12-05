//! Shared constructor-scoped and development populate hooks.
use crate::{SparkXamlLoader, XamlLoadError};
use spark_ui_base::metadata::IServiceProvider;
use spark_ui_base::{BoxedValue, TypeInfo};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub type PopulateOverride =
    Rc<dyn Fn(Option<&Rc<dyn IServiceProvider>>, &BoxedValue) -> Result<(), XamlLoadError>>;

spark_ui_base::spark_thread_local! {
    #[cfg(any(feature = "runtime-populate", test))]
    static SCOPED: RefCell<HashMap<usize, PopulateOverride>> = RefCell::new(HashMap::new());
    #[cfg(all(feature = "hot-reload", debug_assertions))]
    static PERSISTENT: RefCell<HashMap<usize, PopulateOverride>> = RefCell::new(HashMap::new());
}

/// Restores the previous override even when construction unwinds. UI-thread only.
#[must_use]
pub struct PopulateOverrideGuard {
    key: usize,
    previous: Option<PopulateOverride>,
    _thread: std::marker::PhantomData<Rc<()>>,
}
impl Drop for PopulateOverrideGuard {
    fn drop(&mut self) {
        #[cfg(any(feature = "runtime-populate", test))]
        SCOPED.with(|map| {
            let mut map = map.borrow_mut();
            if let Some(previous) = self.previous.take() {
                map.insert(self.key, previous);
            } else {
                map.remove(&self.key);
            }
        });
    }
}
impl SparkXamlLoader {
    /// Constructor overrides take precedence over persistent development overrides.
    #[cfg(any(feature = "runtime-populate", test))]
    pub fn scoped_populate_override(
        class: &'static TypeInfo,
        populate: PopulateOverride,
    ) -> PopulateOverrideGuard {
        let key = class as *const TypeInfo as usize;
        let previous = SCOPED.with(|map| map.borrow_mut().insert(key, populate));
        PopulateOverrideGuard {
            key,
            previous,
            _thread: std::marker::PhantomData,
        }
    }

    #[cfg(all(feature = "hot-reload", debug_assertions))]
    pub fn set_populate_override(
        class: &'static TypeInfo,
        populate: Option<PopulateOverride>,
    ) -> Option<PopulateOverride> {
        PERSISTENT.with(|map| {
            let key = class as *const TypeInfo as usize;
            let mut map = map.borrow_mut();
            match populate {
                Some(populate) => map.insert(key, populate),
                None => map.remove(&key),
            }
        })
    }

    /// Removes only the persistent hook owned by the caller. Safe during TLS
    /// teardown and independent of any active constructor-scoped override.
    #[cfg(all(feature = "hot-reload", debug_assertions))]
    pub fn remove_populate_override(class: &'static TypeInfo, expected: &PopulateOverride) {
        let _ = PERSISTENT.try_with(|map| {
            let key = class as *const TypeInfo as usize;
            let mut map = map.borrow_mut();
            if map
                .get(&key)
                .is_some_and(|current| Rc::ptr_eq(current, expected))
            {
                map.remove(&key);
            }
        });
    }

    #[inline]
    pub fn populate_override(class: &'static TypeInfo) -> Option<PopulateOverride> {
        #[cfg(any(feature = "runtime-populate", test))]
        let key = class as *const TypeInfo as usize;
        #[cfg(any(feature = "runtime-populate", test))]
        let scoped = SCOPED.with(|map| map.borrow().get(&key).cloned());
        #[cfg(any(feature = "runtime-populate", test))]
        if scoped.is_some() {
            return scoped;
        }
        #[cfg(all(feature = "hot-reload", debug_assertions))]
        {
            return PERSISTENT.with(|map| map.borrow().get(&key).cloned());
        }
        #[cfg(not(all(feature = "hot-reload", debug_assertions)))]
        {
            let _ = class;
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spark_ui_controls::Control;
    use std::cell::Cell;
    #[test]
    #[cfg(all(feature = "hot-reload", debug_assertions))]
    fn persistent_cleanup_preserves_other_owners_and_ignores_scoped_hooks() {
        let first: PopulateOverride = Rc::new(|_, _| Ok(()));
        let replacement: PopulateOverride = Rc::new(|_, _| Ok(()));
        SparkXamlLoader::set_populate_override(Control::TYPE, Some(first.clone()));
        SparkXamlLoader::set_populate_override(Control::TYPE, Some(replacement.clone()));
        SparkXamlLoader::remove_populate_override(Control::TYPE, &first);
        assert!(Rc::ptr_eq(
            &SparkXamlLoader::populate_override(Control::TYPE).unwrap(),
            &replacement
        ));
        let scoped: PopulateOverride = Rc::new(|_, _| Ok(()));
        let guard = SparkXamlLoader::scoped_populate_override(Control::TYPE, scoped.clone());
        SparkXamlLoader::remove_populate_override(Control::TYPE, &replacement);
        assert!(Rc::ptr_eq(
            &SparkXamlLoader::populate_override(Control::TYPE).unwrap(),
            &scoped
        ));
        drop(guard);
        assert!(SparkXamlLoader::populate_override(Control::TYPE).is_none());
    }

    #[test]
    fn nested_override_restores_on_unwind() {
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let _outer = SparkXamlLoader::scoped_populate_override(
            Control::TYPE,
            Rc::new(move |_, _| {
                count.set(count.get() + 1);
                Ok(())
            }),
        );
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _inner = SparkXamlLoader::scoped_populate_override(
                Control::TYPE,
                Rc::new(|_, _| panic!("inner")),
            );
            panic!("constructor");
        }));
        assert!(failed.is_err());
        SparkXamlLoader::populate_override(Control::TYPE).unwrap()(
            None,
            &(Rc::new(0_i32) as BoxedValue),
        )
        .unwrap();
        assert_eq!(calls.get(), 1);
        drop(_outer);
        assert!(SparkXamlLoader::populate_override(Control::TYPE).is_none());
    }
}

#[cfg(all(feature = "hot-reload", debug_assertions))]
spark_ui_base::spark_thread_local! {
    static LIVE: RefCell<HashMap<usize, Vec<spark_ui_base::WeakRef<spark_ui_base::SparkObject>>>> = RefCell::new(HashMap::new());
}
impl SparkXamlLoader {
    /// Weakly records a component without retaining it or changing its lifetime.
    #[inline]
    pub fn track_instance<T: spark_ui_base::ObjectType>(
        class: &'static TypeInfo,
        root: &spark_ui_base::Ref<T>,
    ) {
        #[cfg(all(feature = "hot-reload", debug_assertions))]
        LIVE.with(|live| {
            let root: spark_ui_base::Ref<spark_ui_base::SparkObject> = root.clone().upcast();
            let mut live = live.borrow_mut();
            let instances = live.entry(class as *const TypeInfo as usize).or_default();
            instances.retain(|weak| weak.upgrade().is_some());
            if !instances.iter().any(|weak| {
                weak.upgrade()
                    .is_some_and(|existing| existing.ptr_eq(&root))
            }) {
                instances.push(root.downgrade());
            }
        });
        #[cfg(not(all(feature = "hot-reload", debug_assertions)))]
        let _ = (class, root);
    }
    #[cfg(all(feature = "hot-reload", debug_assertions))]
    pub fn live_instances(
        class: &'static TypeInfo,
    ) -> Vec<spark_ui_base::Ref<spark_ui_base::SparkObject>> {
        LIVE.with(|live| {
            let mut live = live.borrow_mut();
            let instances = live.entry(class as *const TypeInfo as usize).or_default();
            instances.retain(|weak| weak.upgrade().is_some());
            instances.iter().filter_map(|weak| weak.upgrade()).collect()
        })
    }
}
