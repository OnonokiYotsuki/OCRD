//! Stands in for Microsoft's `windows` crate: same paths, but only what this program uses.
#![allow(non_snake_case, clashing_extern_declarations, non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, unsafe_op_in_unsafe_fn, clippy::all)]

extern crate self as windows;
pub use windows_core as core;

mod bindings;
pub use bindings::*;
