//! `flutter-bdd-lsp`: the language server behind the Flutter BDD Zed extension.
//!
//! The naming and resolution rules are those of the `bdd_widget_test` package;
//! each module names the upstream file it mirrors, and the tests pin the
//! contract so the rules cannot drift silently.

pub mod bdd_options;
pub mod diacritics;
pub mod feature_parser;
mod js;
pub mod naming;
pub mod server;
pub mod simple_yaml;
pub mod step_index;
pub mod step_resolver;
