use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use uuid::Uuid;

use crate::Actor;
use crate::ports::{BoxFuture, Clock, EventPublisher, IdGenerator, Result, UnitOfWork};

/// An admin actor that no fake store contains.
pub fn admin() -> Actor {
    Actor {
        id: Uuid::from_u128(0xA0),
        is_admin: true,
    }
}

/// A member actor that no fake store contains.
pub fn member() -> Actor {
    Actor {
        id: Uuid::from_u128(0xB0),
        is_admin: false,
    }
}

/// Runs the work directly and counts how many times a transaction was requested.
#[derive(Clone, Default)]
pub struct InlineTransaction {
    runs: Arc<AtomicUsize>,
}

impl InlineTransaction {
    pub fn runs(&self) -> usize {
        self.runs.load(Ordering::SeqCst)
    }
}

impl UnitOfWork for InlineTransaction {
    fn run<'a, T: Send + 'a>(&'a self, work: BoxFuture<'a, Result<T>>) -> BoxFuture<'a, Result<T>> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        work
    }
}

pub struct FixedClock(pub Timestamp);

impl Default for FixedClock {
    fn default() -> Self {
        Self(Timestamp::from_second(1_800_000_000).unwrap())
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.0
    }
}

/// Hands out ids 1, 2, 3...
#[derive(Clone, Default)]
pub struct SequentialIds {
    last: Arc<AtomicU64>,
}

impl IdGenerator for SequentialIds {
    fn next(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.last.fetch_add(1, Ordering::SeqCst) + 1))
    }
}

#[derive(Clone)]
pub struct RecordedEvents<E> {
    events: Arc<Mutex<Vec<E>>>,
}

impl<E> Default for RecordedEvents<E> {
    fn default() -> Self {
        Self { events: Arc::default() }
    }
}

impl<E: Clone> RecordedEvents<E> {
    pub fn all(&self) -> Vec<E> {
        self.events.lock().unwrap().clone()
    }
}

impl<E: Send + 'static> EventPublisher<E> for RecordedEvents<E> {
    async fn publish(&self, events: Vec<E>) -> Result<()> {
        self.events.lock().unwrap().extend(events);
        Ok(())
    }
}
