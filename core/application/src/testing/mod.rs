//! In-memory fakes for the ports, for the use cases' tests and other crates' test suites.

mod fakes;

pub use fakes::{FixedClock, InlineTransaction, RecordedEvents, SequentialIds, admin, member};
