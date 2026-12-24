//! Things that went wrong once, or easily could. `check.sh` runs the tests of this
//! crate twice: as compiled code, and with every function interpreted.
mod names;
mod shapes;
mod state;
mod text;

pub use names::pick;
