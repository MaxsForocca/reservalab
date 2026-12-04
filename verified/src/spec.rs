//! Especificación formal de ReservaLab (etapa 3).
//!
//! SOLO tipos y funciones `spec`: dicen QUÉ debe cumplirse, no cómo.
//! Cada definición indica la decisión de `docs/intent.md` de la que proviene.
//! Cambiar este archivo requiere aprobación del usuario (CLAUDE.md, regla 1).

use vstd::prelude::*;

verus! {

/// Una fila de la tabla de reservas. Tiempos en minutos desde epoch (UTC).
pub struct Reserva {
    pub id: u64,
    pub recurso: u64,
    pub usuario: u64,
    pub inicio: u64,
    pub fin: u64,
    /// D11: cancelar no borra; marca la reserva.
    pub cancelada: bool,
}

/// Rol del usuario autenticado (lo aporta el token, T4).
pub enum Rol {
    Estudiante,
    Admin,
}

/// Resultado de rechazo de `flujo_reservar` (enum propio: no comparte variantes con cancelar).
pub enum ErrorReserva {
    /// D2, D6, D9 -> HTTP 400
    Invalida,
    /// D1, D3, D12 -> HTTP 409
    Conflicto,
    /// Fallo real de una operación confiable (solo si `bd.fallo()`) -> HTTP 500
    FalloBd,
}

/// Resultado de rechazo de `flujo_cancelar`.
pub enum ErrorCancelar {
    /// D17 -> HTTP 404
    NoExiste,
    /// D5, D18 -> HTTP 403
    NoAutorizado,
    /// D13 -> HTTP 409
    YaCancelada,
    /// Fallo real de una operación confiable (solo si `bd.fallo()`) -> HTTP 500
    FalloBd,
}

// ---------------------------------------------------------------------------
// Reservar
// ---------------------------------------------------------------------------

/// D6: duración máxima de una reserva, en minutos (inclusive).
pub open spec fn duracion_maxima() -> int {
    240
}

/// D1 + D3: dos reservas se solapan si son del mismo recurso y sus intervalos
/// semiabiertos `[inicio, fin)` comparten algún minuto.
pub open spec fn se_solapan(a: Reserva, b: Reserva) -> bool {
    a.recurso == b.recurso && a.inicio < b.fin && b.inicio < a.fin
}

/// D12: `n` no choca con ninguna reserva NO cancelada de `xs`.
pub open spec fn sin_conflicto(n: Reserva, xs: Seq<Reserva>) -> bool {
    forall|i: int| 0 <= i < xs.len() && !(#[trigger] xs[i]).cancelada ==> !se_solapan(n, xs[i])
}

/// D2 + D6 + D9: horario válido respecto del instante `ahora`.
pub open spec fn reserva_valida(n: Reserva, ahora: u64) -> bool {
    &&& ahora <= n.inicio
    &&& n.inicio < n.fin
    &&& n.fin - n.inicio <= duracion_maxima()
}

/// D4 + D10: una reserva se acepta si y solo si es válida y no tiene conflicto.
/// No depende del rol: el administrador no tiene excepción.
pub open spec fn aceptable(n: Reserva, xs: Seq<Reserva>, ahora: u64) -> bool {
    reserva_valida(n, ahora) && sin_conflicto(n, xs)
}

/// D11 + D14: la reserva que se inserta. El usuario es el del token; nace no cancelada.
pub open spec fn nueva_reserva(id: u64, recurso: u64, usuario: u64, inicio: u64, fin: u64) -> Reserva {
    Reserva { id, recurso, usuario, inicio, fin, cancelada: false }
}

// ---------------------------------------------------------------------------
// Cancelar
// ---------------------------------------------------------------------------

pub open spec fn es_admin(rol: Rol) -> bool {
    rol is Admin
}

/// D5: solo el dueño o un administrador están autorizados.
pub open spec fn autorizado_a_cancelar(rol: Rol, usuario: u64, r: Reserva) -> bool {
    es_admin(rol) || r.usuario == usuario
}

/// D5 + D13 + D15: se puede cancelar si y solo si está autorizado y aún no está cancelada.
/// No depende del reloj (D15).
pub open spec fn cancelable(rol: Rol, usuario: u64, r: Reserva) -> bool {
    autorizado_a_cancelar(rol, usuario, r) && !r.cancelada
}

/// D11: efecto de cancelar `id` sobre la tabla: se marca, no se borra; el resto no cambia.
pub open spec fn cancelar_en(s: Seq<Reserva>, id: u64) -> Seq<Reserva> {
    s.map_values(
        |r: Reserva|
            if r.id == id {
                Reserva {
                    id: r.id,
                    recurso: r.recurso,
                    usuario: r.usuario,
                    inicio: r.inicio,
                    fin: r.fin,
                    cancelada: true,
                }
            } else {
                r
            },
    )
}

/// Los ids de la tabla son únicos (clave primaria; supuesto T0/T7).
pub open spec fn ids_unicos(s: Seq<Reserva>) -> bool {
    forall|i: int, j: int|
        0 <= i < s.len() && 0 <= j < s.len() && (#[trigger] s[i]).id == (#[trigger] s[j]).id ==> i == j
}

/// D17: existe en la tabla una reserva con ese id.
pub open spec fn existe_id(s: Seq<Reserva>, id: u64) -> bool {
    exists|i: int| 0 <= i < s.len() && (#[trigger] s[i]).id == id
}

} // verus!
