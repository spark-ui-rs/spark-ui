use super::{IObservable, IObserver, LightweightSubject};

/// An observer that is an observable as well.
pub trait ISparkSubject<T>: IObserver<T> + IObservable<T> {}

impl<T: Clone + 'static> ISparkSubject<T> for LightweightSubject<T> {}
