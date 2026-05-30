//! `mealplan` — a CLI meal planner with integer-only nutrition math.
//!
//! From a persisted [`profile::Profile`] the [`guidelines`] model derives
//! WHO/FAO-aligned daily targets; [`plan`] builds and revises a seven-day
//! plan via the [`ideator`] seam (the sole, trait-isolated LLM
//! dependency); [`shopping`] consolidates it; [`store`] persists state
//! behind a seam. [`service`] is the high-level API the [`cli`] adapts.
//!
//! Architectural invariant: no floating point anywhere — all energy,
//! mass, and ratio math is integer/fixed-point via [`units`].

pub mod cli;
pub mod error;
pub mod food;
pub mod gui;
pub mod guidelines;
pub mod ideator;
pub mod plan;
pub mod profile;
pub mod service;
pub mod shopping;
pub mod store;
pub mod units;
