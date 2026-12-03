use std::sync::{Condvar, Mutex};
use std::thread::{self, ThreadId};

#[derive(Default)]
struct Ownership {
    owner: Option<ThreadId>,
    depth: usize,
}

struct RecursiveMutex {
    ownership: Mutex<Ownership>,
    released: Condvar,
}

impl RecursiveMutex {
    const fn new() -> Self {
        Self {
            ownership: Mutex::new(Ownership {
                owner: None,
                depth: 0,
            }),
            released: Condvar::new(),
        }
    }

    fn lock(&self) {
        let caller = thread::current().id();
        let state = self.ownership.lock().unwrap();
        let mut state = self
            .released
            .wait_while(state, |s| s.owner.is_some_and(|id| id != caller))
            .unwrap();
        state.owner = Some(caller);
        state.depth += 1;
    }

    fn unlock(&self) {
        let mut state = self.ownership.lock().unwrap();
        debug_assert_eq!(state.owner, Some(thread::current().id()));
        state.depth -= 1;
        if state.depth == 0 {
            state.owner = None;
            self.released.notify_one();
        }
    }
}

static GLOBAL: RecursiveMutex = RecursiveMutex::new();

#[no_mangle]
extern "C" fn _global_lock() {
    GLOBAL.lock();
}

#[no_mangle]
extern "C" fn _global_unlock() {
    GLOBAL.unlock();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn ownership_survives_nested_unlock() {
        let mutex = RecursiveMutex::new();
        mutex.lock();
        mutex.lock();
        thread::scope(|scope| {
            let (tx, rx) = mpsc::channel();
            let mutex = &mutex;
            scope.spawn(move || {
                mutex.lock();
                tx.send(()).unwrap();
                mutex.unlock();
            });
            mutex.unlock();
            assert!(rx.try_recv().is_err());
            mutex.unlock();
            rx.recv().unwrap();
        });
    }
}
