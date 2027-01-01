//! An ahead-of-time compiler from a Python subset to native executables.
//!
//! Pipeline: source -> [`lexer`] -> [`parser`] -> [`modules`] -> [`semantic`] -> [`ir`] ->
//! [`codegen`] (object file) -> [`driver`] (linked with [`runtime`]).

pub mod codegen;
mod copies;
pub mod driver;
pub mod error;
pub mod ir;
pub mod lexer;
pub mod modules;
mod made_classes;
mod named_tuples;
pub mod parser;
mod patterns;
pub mod python;
mod rebinding;
pub mod runtime;
pub mod semantic;
mod typing;
