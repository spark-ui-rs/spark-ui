//! Fine-grained reactivity: signals, effects, memos, batching.
//!
//! Single-threaded by design (one runtime per thread) — the same constraint the browser
//! imposes, so desktop and wasm share one model. Handles are `Copy` ids into the runtime,
//! not `Rc`s, so closures capture them freely.
//!
//! Scheduling: `set` marks subscribers pending; pending effects run in creation order
//! (a `BTreeSet` of ids), so a memo created before its readers settles first.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::marker::PhantomData;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct SignalId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EffectId(usize);

struct SignalSlot {
    value: Option<Box<dyn Any>>,
    subscribers: HashSet<EffectId>,
}

struct EffectSlot {
    run: Option<Box<dyn FnMut()>>,
    deps: HashSet<SignalId>,
    alive: bool,
}

#[derive(Default)]
struct Runtime {
    signals: Vec<SignalSlot>,
    effects: Vec<EffectSlot>,
    observer: Vec<EffectId>,
    pending: BTreeSet<EffectId>,
    batch_depth: usize,
    flushing: bool,
    effect_runs: usize,
}

thread_local! {
    static RT: RefCell<Runtime> = RefCell::new(Runtime::default());
}

/// A reactive cell. `Copy`; reading inside an effect subscribes that effect.
pub struct Signal<T> {
    id: SignalId,
    _t: PhantomData<fn() -> T>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Signal<T> {}

pub fn signal<T: 'static>(value: T) -> Signal<T> {
    RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        rt.signals.push(SignalSlot {
            value: Some(Box::new(value)),
            subscribers: HashSet::new(),
        });
        Signal {
            id: SignalId(rt.signals.len() - 1),
            _t: PhantomData,
        }
    })
}

impl<T: 'static> Signal<T> {
    /// Borrow the value; subscribes the running effect, if any.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        track(self.id);
        self.with_untracked(f)
    }

    pub fn with_untracked<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        // Take the value out so `f` may itself read other signals without a double borrow.
        let boxed = RT.with(|rt| rt.borrow_mut().signals[self.id.0].value.take());
        let boxed = boxed.expect("signal read re-entrantly from inside its own `with`");
        let out = f(boxed
            .downcast_ref::<T>()
            .expect("signal type is fixed by its handle"));
        RT.with(|rt| rt.borrow_mut().signals[self.id.0].value = Some(boxed));
        out
    }

    /// Mutate in place and notify subscribers.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        let boxed = RT.with(|rt| rt.borrow_mut().signals[self.id.0].value.take());
        let mut boxed = boxed.expect("signal written re-entrantly from inside its own `with`");
        f(boxed
            .downcast_mut::<T>()
            .expect("signal type is fixed by its handle"));
        RT.with(|rt| {
            let mut rt = rt.borrow_mut();
            let slot = &mut rt.signals[self.id.0];
            slot.value = Some(boxed);
            let subs: Vec<EffectId> = slot.subscribers.iter().copied().collect();
            rt.pending.extend(subs);
        });
        flush();
    }

    pub fn set(&self, value: T) {
        self.update(|v| *v = value);
    }
}

impl<T: Clone + 'static> Signal<T> {
    pub fn get(&self) -> T {
        self.with(T::clone)
    }

    pub fn get_untracked(&self) -> T {
        self.with_untracked(T::clone)
    }
}

fn track(id: SignalId) {
    RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        if let Some(&obs) = rt.observer.last() {
            rt.signals[id.0].subscribers.insert(obs);
            rt.effects[obs.0].deps.insert(id);
        }
    });
}

/// Run `f` now and again whenever a signal it read changes.
pub fn effect(f: impl FnMut() + 'static) -> EffectId {
    let id = RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        rt.effects.push(EffectSlot {
            run: Some(Box::new(f)),
            deps: HashSet::new(),
            alive: true,
        });
        EffectId(rt.effects.len() - 1)
    });
    run_effect(id);
    id
}

/// Derived value: recomputes when its inputs change, notifies only when the result differs.
pub fn memo<T: Clone + PartialEq + 'static>(mut f: impl FnMut() -> T + 'static) -> Signal<T> {
    let out: Rc<Cell<Option<Signal<T>>>> = Rc::new(Cell::new(None));
    let slot = out.clone();
    effect(move || {
        let v = f();
        match slot.get() {
            None => slot.set(Some(signal(v))),
            Some(s) => {
                if s.with_untracked(|old| *old != v) {
                    s.set(v);
                }
            }
        }
    });
    out.get().expect("memo effect runs once at creation")
}

/// Coalesce writes: effects run once, after `f` returns.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    RT.with(|rt| rt.borrow_mut().batch_depth += 1);
    let r = f();
    RT.with(|rt| rt.borrow_mut().batch_depth -= 1);
    flush();
    r
}

/// Read signals inside `f` without subscribing the running effect.
pub fn untrack<R>(f: impl FnOnce() -> R) -> R {
    let saved = RT.with(|rt| std::mem::take(&mut rt.borrow_mut().observer));
    let r = f();
    RT.with(|rt| rt.borrow_mut().observer = saved);
    r
}

pub fn dispose(id: EffectId) {
    RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        let deps: Vec<SignalId> = rt.effects[id.0].deps.drain().collect();
        for d in deps {
            rt.signals[d.0].subscribers.remove(&id);
        }
        let slot = &mut rt.effects[id.0];
        slot.alive = false;
        slot.run = None;
        rt.pending.remove(&id);
    });
}

/// Total effect executions on this thread — a test probe for "did it re-run?".
pub fn effect_runs() -> usize {
    RT.with(|rt| rt.borrow().effect_runs)
}

fn run_effect(id: EffectId) {
    let run = RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        if !rt.effects[id.0].alive {
            return None;
        }
        // Dependencies are re-discovered on every run (dynamic tracking).
        let deps: Vec<SignalId> = rt.effects[id.0].deps.drain().collect();
        for d in deps {
            rt.signals[d.0].subscribers.remove(&id);
        }
        rt.observer.push(id);
        rt.effect_runs += 1;
        rt.effects[id.0].run.take()
    });
    let Some(mut run) = run else { return };
    run();
    RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        rt.observer.pop();
        let slot = &mut rt.effects[id.0];
        if slot.alive {
            slot.run = Some(run);
        }
    });
}

fn flush() {
    let start = RT.with(|rt| {
        let mut rt = rt.borrow_mut();
        if rt.batch_depth > 0 || rt.flushing {
            return false;
        }
        rt.flushing = true;
        true
    });
    if !start {
        return;
    }
    while let Some(next) = RT.with(|rt| rt.borrow_mut().pending.pop_first()) {
        run_effect(next);
    }
    RT.with(|rt| rt.borrow_mut().flushing = false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_reruns_on_write_and_only_then() {
        let s = signal(1);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        effect(move || log.borrow_mut().push(s.get()));
        s.set(2);
        s.set(3);
        assert_eq!(*seen.borrow(), vec![1, 2, 3]);
    }

    #[test]
    fn batch_coalesces_writes_into_one_run() {
        let a = signal(1);
        let b = signal(10);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        effect(move || log.borrow_mut().push(a.get() + b.get()));
        batch(|| {
            a.set(2);
            b.set(20);
        });
        assert_eq!(*seen.borrow(), vec![11, 22]);
    }

    #[test]
    fn memo_stops_propagation_when_result_is_equal() {
        let n = signal(1);
        let parity = memo(move || n.get() % 2);
        let runs = Rc::new(Cell::new(0));
        let r = runs.clone();
        effect(move || {
            parity.get();
            r.set(r.get() + 1);
        });
        n.set(3); // parity still 1 → downstream must not re-run
        assert_eq!(runs.get(), 1);
        n.set(4);
        assert_eq!(runs.get(), 2);
    }

    #[test]
    fn dependencies_are_dynamic() {
        let flag = signal(true);
        let a = signal("a");
        let b = signal("b");
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        effect(move || {
            log.borrow_mut()
                .push(if flag.get() { a.get() } else { b.get() })
        });
        flag.set(false);
        a.set("A"); // no longer a dependency
        b.set("B");
        assert_eq!(*seen.borrow(), vec!["a", "b", "B"]);
    }

    #[test]
    fn disposed_effect_never_runs_again() {
        let s = signal(0);
        let runs = Rc::new(Cell::new(0));
        let r = runs.clone();
        let e = effect(move || {
            s.get();
            r.set(r.get() + 1);
        });
        dispose(e);
        s.set(1);
        assert_eq!(runs.get(), 1);
    }
}
