//! The unit tests of the crate, as a module tree of the library.

mod async_ordering_tests;
mod cancellation_tests;
mod executor_tests;
mod observable_collection_tests;
mod oneshot_tests;
mod property_path_tests;
mod shared_tests;
mod slot_order_map_tests;
#[cfg(any(
    target_os = "android",
    spark_tls_table,
    all(test, any(target_os = "linux", target_os = "macos"))
))]
mod spark_thread_local_tests;
mod subscription_tests;
mod synchronization_context_tests;
mod task_tests;
