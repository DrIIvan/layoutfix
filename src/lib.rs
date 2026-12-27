pub mod convert;
pub mod table;
#[cfg(windows)]
pub mod win;

pub use convert::Direction;
pub use table::LayoutTable;

#[cfg(test)]
mod prop_tests;

// lib.rs — добавь:
#[cfg(windows)] pub mod ffi;
#[cfg(windows)] pub mod clip;
#[cfg(windows)] pub mod send;
#[cfg(windows)] pub mod app;
pub mod log;