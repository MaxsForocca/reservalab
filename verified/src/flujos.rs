//! Flujos verificados (K3, K4): orquestan las operaciones confiables de `tcb.rs`.
//! El handler HTTP solo desempaqueta la petición y llama a estos flujos.

use crate::reglas::*;
use crate::spec::*;
use crate::tcb::*;
use vstd::prelude::*;

verus! {

/// Si `xs` son exactamente las filas de `v` del recurso de `n`, el conflicto contra `xs`
/// equivale al conflicto contra toda la tabla (las filas de otros recursos nunca se solapan, D3).
proof fn lema_filtro_recurso(n: Reserva, xs: Seq<Reserva>, v: Seq<Reserva>)
    requires
        forall|r: Reserva| #[trigger] xs.contains(r) <==> (v.contains(r) && r.recurso == n.recurso),
    ensures
        sin_conflicto(n, xs) <==> sin_conflicto(n, v),
{
    if sin_conflicto(n, v) {
        assert forall|i: int| 0 <= i < xs.len() && !(#[trigger] xs[i]).cancelada implies !se_solapan(
            n,
            xs[i],
        ) by {
            assert(xs.contains(xs[i]));
            let j = choose|j: int| 0 <= j < v.len() && v[j] == xs[i];
            assert(v[j] == xs[i]);
        }
    }
    if sin_conflicto(n, xs) {
        assert forall|j: int| 0 <= j < v.len() && !(#[trigger] v[j]).cancelada implies !se_solapan(
            n,
            v[j],
        ) by {
            if v[j].recurso == n.recurso {
                assert(v.contains(v[j]));
                assert(xs.contains(v[j]));
                let i = choose|i: int| 0 <= i < xs.len() && xs[i] == v[j];
                assert(xs[i] == v[j]);
            }
        }
    }
}

/// El id no influye en la regla de aceptación.
proof fn lema_id_irrelevante(a: Reserva, b: Reserva, xs: Seq<Reserva>, ahora: u64)
    requires
        a.recurso == b.recurso,
        a.inicio == b.inicio,
        a.fin == b.fin,
    ensures
        aceptable(a, xs, ahora) <==> aceptable(b, xs, ahora),
{
    assert(forall|r: Reserva| se_solapan(a, r) <==> se_solapan(b, r));
}

/// Flujo de reserva: valida -> consulta -> `puede_reservar` -> insertar -> confirmar.
pub fn flujo_reservar(bd: &mut Bd, usuario: u64, recurso: u64, inicio: u64, fin: u64, ahora: u64) -> (res:
    Result<u64, ErrorReserva>)
    requires
        !old(bd).fallo(),
        !old(bd).confirmada(),
        ids_unicos(old(bd).vista()),
    ensures
// C3
        !final(bd).fallo() ==> (res is Ok <==> aceptable(
            nueva_reserva(0, recurso, usuario, inicio, fin),
            old(bd).vista(),
            ahora,
        )),
        // C4
        res matches Ok(id) ==> aceptable(
            nueva_reserva(id, recurso, usuario, inicio, fin),
            old(bd).vista(),
            ahora,
        ),
        // C5
        res matches Ok(id) ==> final(bd).confirmada() && final(bd).vista() == old(bd).vista().push(
            nueva_reserva(id, recurso, usuario, inicio, fin),
        ) && final(bd).persistida() == final(bd).vista(),
        // C6
        (res matches Err(ErrorReserva::Invalida)) <==> !reserva_valida(
            nueva_reserva(0, recurso, usuario, inicio, fin),
            ahora,
        ),
        // C7
        res matches Err(ErrorReserva::Conflicto) ==> reserva_valida(
            nueva_reserva(0, recurso, usuario, inicio, fin),
            ahora,
        ) && !sin_conflicto(nueva_reserva(0, recurso, usuario, inicio, fin), old(bd).vista()),
        // C8
        (res matches Err(ErrorReserva::Invalida) || res matches Err(ErrorReserva::Conflicto))
            ==> final(bd).vista() == old(bd).vista() && !final(bd).confirmada() && final(bd).persistida() == old(
            bd,
        ).persistida(),
        // C9
        (res matches Err(ErrorReserva::FalloBd)) <==> final(bd).fallo(),
{
    let n = Reserva { id: 0, recurso, usuario, inicio, fin, cancelada: false };
    // C6: se valida antes de cualquier operación de `Bd`.
    if !horario_valido(&n, ahora) {
        return Err(ErrorReserva::Invalida);
    }
    let xs = match bd.reservas_del_recurso(recurso) {
        Ok(xs) => xs,
        Err(_) => return Err(ErrorReserva::FalloBd),
    };
    proof {
        lema_filtro_recurso(n, xs@, old(bd).vista());
    }
    if !puede_reservar(&n, &xs, ahora) {
        return Err(ErrorReserva::Conflicto);
    }
    let id = match bd.insertar(recurso, usuario, inicio, fin) {
        Ok(id) => id,
        Err(_) => return Err(ErrorReserva::FalloBd),
    };
    match bd.confirmar() {
        Ok(()) => {},
        Err(_) => return Err(ErrorReserva::FalloBd),
    }
    proof {
        lema_id_irrelevante(
            nueva_reserva(id, recurso, usuario, inicio, fin),
            n,
            old(bd).vista(),
            ahora,
        );
    }
    Ok(id)
}

/// Flujo de cancelación: obtener -> autorización -> estado -> marcar -> confirmar.
pub fn flujo_cancelar(bd: &mut Bd, rol: &Rol, usuario: u64, id: u64) -> (res: Result<(), ErrorCancelar>)
    requires
        !old(bd).fallo(),
        !old(bd).confirmada(),
        ids_unicos(old(bd).vista()),
    ensures
// C10
        !final(bd).fallo() ==> (res is Ok <==> exists|i: int|
            0 <= i < old(bd).vista().len() && (#[trigger] old(bd).vista()[i]).id == id && cancelable(
                *rol,
                usuario,
                old(bd).vista()[i],
            )),
        // C11
        res is Ok ==> exists|i: int|
            0 <= i < old(bd).vista().len() && (#[trigger] old(bd).vista()[i]).id == id && cancelable(
                *rol,
                usuario,
                old(bd).vista()[i],
            ),
        // C12
        res is Ok ==> final(bd).confirmada() && final(bd).vista() == cancelar_en(old(bd).vista(), id) && final(bd).persistida()
            == final(bd).vista(),
        // C13
        !final(bd).fallo() ==> ((res matches Err(ErrorCancelar::NoExiste)) <==> !existe_id(old(bd).vista(), id)),
        // C14
        res matches Err(ErrorCancelar::NoAutorizado) ==> exists|i: int|
            0 <= i < old(bd).vista().len() && (#[trigger] old(bd).vista()[i]).id == id
                && !autorizado_a_cancelar(*rol, usuario, old(bd).vista()[i]),
        // C15
        res matches Err(ErrorCancelar::YaCancelada) ==> exists|i: int|
            0 <= i < old(bd).vista().len() && (#[trigger] old(bd).vista()[i]).id == id
                && autorizado_a_cancelar(*rol, usuario, old(bd).vista()[i]) && old(bd).vista()[i].cancelada,
        // C16
        !(res is Ok || res matches Err(ErrorCancelar::FalloBd)) ==> final(bd).vista() == old(bd).vista()
            && !final(bd).confirmada() && final(bd).persistida() == old(bd).persistida(),
        // C17
        (res matches Err(ErrorCancelar::FalloBd)) <==> final(bd).fallo(),
{
    let r = match bd.obtener_reserva(id) {
        Ok(Some(r)) => r,
        Ok(None) => return Err(ErrorCancelar::NoExiste),
        Err(_) => return Err(ErrorCancelar::FalloBd),
    };
    // `r` es la única fila con ese id (ids_unicos, T0/T7).
    let ghost j = choose|j: int| 0 <= j < old(bd).vista().len() && old(bd).vista()[j] == r;
    proof {
        assert(old(bd).vista()[j] == r);
        assert(existe_id(old(bd).vista(), id));
        assert forall|i: int|
            0 <= i < old(bd).vista().len() && (#[trigger] old(bd).vista()[i]).id == id implies old(
                bd,
            ).vista()[i] == r by {
            assert(ids_unicos(old(bd).vista()));
            assert(old(bd).vista()[i].id == old(bd).vista()[j].id);
        }
    }
    if !puede_cancelar(rol, usuario, &r) {
        // D18: la autorización se comprueba antes que el estado.
        if !esta_autorizado(rol, usuario, &r) {
            return Err(ErrorCancelar::NoAutorizado);
        } else {
            return Err(ErrorCancelar::YaCancelada);
        }
    }
    match bd.marcar_cancelada(id) {
        Ok(()) => {},
        Err(_) => return Err(ErrorCancelar::FalloBd),
    }
    match bd.confirmar() {
        Ok(()) => {},
        Err(_) => return Err(ErrorCancelar::FalloBd),
    }
    Ok(())
}

} // verus!
