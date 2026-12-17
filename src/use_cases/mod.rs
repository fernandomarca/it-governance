//! Composition root: wires each core use case to the framework's adapters, one module per
//! bounded context, so handlers call `use_cases::change_management::create_gmud()`.

pub mod change_management;

/// The unit of work every context's writes run in.
type Transaction = infrastructure::shared::LaravelUnitOfWork;
