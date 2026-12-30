//! Things that went wrong once, or easily could. `check.sh` runs the tests of this
//! crate twice: as compiled code, and with every function interpreted.
pub mod generic;
pub mod points;
pub mod refs;
pub mod jump;
pub mod last;
pub mod sets;
pub mod parts;
pub mod signs;
pub mod twice;
pub mod odd;
pub mod page;
pub mod sorts;
pub mod results;
mod asked;
mod behind;
pub mod bound;
mod found;
mod maps;
mod muts;
mod grown;
mod hooks;
mod into;
mod items;
mod kept;
mod left_out;
mod core;
mod lent;
mod names;
mod numbers;
mod own_way;
mod owned;
mod rotated;
mod same;
mod shapes;
mod slices;
mod small;
mod state;
mod tables;
mod threads;
mod text;
mod texts;
mod unseen;

pub use names::pick;
/// What goes wrong here, in short.
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
