//! Reglas puras de ReservaLab (K1): C1 y C2.

use crate::spec::*;
use vstd::prelude::*;

verus! {

/// Auxiliar: el horario cumple D2, D6 y D9.
pub fn horario_valido(n: &Reserva, ahora: u64) -> (ok: bool)
    ensures
        ok <==> reserva_valida(*n, ahora),
{
    ahora <= n.inicio && n.inicio < n.fin && n.fin - n.inicio <= 240
}

/// C1: se acepta si y solo si es válida y no choca con ninguna reserva no cancelada de `xs`.
pub fn puede_reservar(n: &Reserva, xs: &Vec<Reserva>, ahora: u64) -> (ok: bool)
    ensures
        ok <==> aceptable(*n, xs@, ahora),
{
    if !horario_valido(n, ahora) {
        return false;
    }
    let mut i: usize = 0;
    while i < xs.len()
        invariant
            0 <= i <= xs.len(),
            reserva_valida(*n, ahora),
            forall|k: int| 0 <= k < i && !(#[trigger] xs@[k]).cancelada ==> !se_solapan(*n, xs@[k]),
        decreases xs.len() - i,
    {
        let r = &xs[i];
        if !r.cancelada && r.recurso == n.recurso && n.inicio <= r.fin && r.inicio < n.fin {
            assert(!sin_conflicto(*n, xs@)) by {
                assert(!xs@[i as int].cancelada && se_solapan(*n, xs@[i as int]));
            }
            return false;
        }
        i += 1;
    }
    true
}

/// Auxiliar: D5 (dueño o administrador).
pub fn esta_autorizado(rol: &Rol, usuario: u64, r: &Reserva) -> (ok: bool)
    ensures
        ok <==> autorizado_a_cancelar(*rol, usuario, *r),
{
    match rol {
        Rol::Admin => true,
        Rol::Estudiante => r.usuario == usuario,
    }
}

/// C2: se puede cancelar si y solo si está autorizado y la reserva no está cancelada.
pub fn puede_cancelar(rol: &Rol, usuario: u64, r: &Reserva) -> (ok: bool)
    ensures
        ok <==> cancelable(*rol, usuario, *r),
{
    esta_autorizado(rol, usuario, r) && !r.cancelada
}

} // verus!
