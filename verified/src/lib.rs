//! Núcleo verificado de ReservaLab.
//!
//! Estado: etapa 3. `spec.rs` contiene la especificación; `/pdd-prove` agrega la lógica real y `tcb.rs`.
//! `maximo` es la función de humo de la etapa 0 (se retira en /pdd-prove).

pub mod spec;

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
