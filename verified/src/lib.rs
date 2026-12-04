//! Núcleo verificado de ReservaLab.
//!
//! - `spec`: especificación aprobada (solo funciones `spec`).
//! - `reglas`: reglas puras verificadas (C1, C2).
//! - `flujos`: flujos verificados de reserva y cancelación (C3–C17).
//! - `tcb`: única frontera de confianza (supuestos de docs/tcb.md).

pub mod flujos;
pub mod reglas;
pub mod spec;
pub mod tcb;
