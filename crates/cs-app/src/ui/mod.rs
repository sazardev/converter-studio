//! Atomic design system for Converter Studio.
//!
//! - [`atoms`]: indivisible visual primitives (buttons, inputs, icons, dots).
//! - [`molecules`]: small compositions of atoms (fields, cards, rows, headers).
//! - [`organisms`]: larger reusable shell blocks (sidebar, topbar, page surface).
//!
//! Templates and pages live in `crate::app` (`shell` + view modules).

pub mod atoms;
pub mod molecules;
pub mod organisms;
