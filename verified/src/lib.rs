//! Núcleo verificado de ReservaLab.
//!
//! Estado: crate de humo (etapa 0). Solo sirve para comprobar que Verus y cargo funcionan.
//! `/pdd-plan` agrega `spec.rs` y `/pdd-prove` agrega la lógica real y `tcb.rs`.

use vstd::prelude::*;

verus! {

/// Función de humo: Verus debe demostrar ambas cláusulas.
pub fn maximo(a: u64, b: u64) -> (m: u64)
    ensures
        m >= a && m >= b,
        m == a || m == b,
{
    if a >= b { a } else { b }
}

} // verus!

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn maximo_basico() {
        assert_eq!(maximo(3, 7), 7);
        assert_eq!(maximo(7, 3), 7);
        assert_eq!(maximo(5, 5), 5);
    }
}
