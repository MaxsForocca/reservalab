//! Frontera de confianza (TCB). ÚNICO archivo con supuestos de confianza (CLAUDE.md, regla 3).
//!
//! Cada supuesto tiene su fila en `docs/tcb.md`. Los contratos de aquí NO se demuestran: se asumen y se
//! comprueban empíricamente (K7, K10).
//!
//! Estado: paso a (K0). Solo firmas y contratos aprobados de las operaciones que usan los flujos.
//! Los cuerpos (rusqlite), `abrir`, `recurso_existe`, `reloj_ahora` y `Drop` se implementan en K2 (paso b).

use crate::spec::*;
use vstd::prelude::*;

verus! {

/// Error opaco de una operación de `Bd`: un fallo real del motor (T11).
pub struct ErrorBd;

/// T0: una transacción abierta sobre la BD. Contenido opaco para Verus.
#[verifier::external_body]
pub struct Bd {
    _pendiente_k2: (),
}

impl Bd {
    /// Modelo: tabla `reservas` dentro de la transacción en curso (canceladas incluidas).
    pub uninterp spec fn vista(&self) -> Seq<Reserva>;

    /// Modelo: contenido guardado de la tabla (lo que vería otra conexión).
    pub uninterp spec fn persistida(&self) -> Seq<Reserva>;

    /// Modelo: alguna operación confiable devolvió `Err` en esta transacción.
    pub uninterp spec fn fallo(&self) -> bool;

    /// Modelo: ya se hizo `COMMIT` de esta transacción.
    pub uninterp spec fn confirmada(&self) -> bool;
}

/// TG (caso `Ok`): `fallo`, `confirmada` y `persistida` no cambian.
pub open spec fn tg_ok(antes: Bd, despues: Bd) -> bool {
    &&& despues.fallo() == antes.fallo()
    &&& despues.confirmada() == antes.confirmada()
    &&& despues.persistida() == antes.persistida()
}

/// TG (caso `Err`): queda marcado el fallo y lo guardado no cambia.
pub open spec fn tg_err(antes: Bd, despues: Bd) -> bool {
    &&& despues.fallo()
    &&& despues.persistida() == antes.persistida()
}

impl Bd {
    /// T1 + TG.
    #[verifier::external_body]
    pub fn reservas_del_recurso(&mut self, recurso: u64) -> (res: Result<Vec<Reserva>, ErrorBd>)
        requires
            !old(self).confirmada(),
        ensures
            final(self).vista() == old(self).vista(),
            res is Ok ==> tg_ok(*old(self), *final(self)),
            res is Err ==> tg_err(*old(self), *final(self)),
            res matches Ok(xs) ==> forall|r: Reserva|
                #[trigger] xs@.contains(r) <==> (old(self).vista().contains(r) && r.recurso == recurso),
    {
        unimplemented!("K2 (paso b)")
    }

    /// T2 + TG.
    #[verifier::external_body]
    pub fn insertar(&mut self, recurso: u64, usuario: u64, inicio: u64, fin: u64) -> (res: Result<u64, ErrorBd>)
        requires
            !old(self).confirmada(),
        ensures
            res is Ok ==> tg_ok(*old(self), *final(self)),
            res is Err ==> tg_err(*old(self), *final(self)),
            res matches Ok(id) ==> !existe_id(old(self).vista(), id) && final(self).vista() == old(self).vista().push(
                nueva_reserva(id, recurso, usuario, inicio, fin),
            ),
    {
        unimplemented!("K2 (paso b)")
    }

    /// T7 + TG.
    #[verifier::external_body]
    pub fn obtener_reserva(&mut self, id: u64) -> (res: Result<Option<Reserva>, ErrorBd>)
        requires
            !old(self).confirmada(),
        ensures
            final(self).vista() == old(self).vista(),
            res is Ok ==> tg_ok(*old(self), *final(self)),
            res is Err ==> tg_err(*old(self), *final(self)),
            res matches Ok(Some(r)) ==> old(self).vista().contains(r) && r.id == id,
            res matches Ok(None) ==> !existe_id(old(self).vista(), id),
    {
        unimplemented!("K2 (paso b)")
    }

    /// T8 + TG.
    #[verifier::external_body]
    pub fn marcar_cancelada(&mut self, id: u64) -> (res: Result<(), ErrorBd>)
        requires
            !old(self).confirmada(),
        ensures
            res is Ok ==> tg_ok(*old(self), *final(self)),
            res is Err ==> tg_err(*old(self), *final(self)),
            res is Ok ==> final(self).vista() == cancelar_en(old(self).vista(), id),
    {
        unimplemented!("K2 (paso b)")
    }

    /// T10 (commit). Excepción de TG: en `Ok` cambian `confirmada` y `persistida`.
    #[verifier::external_body]
    pub fn confirmar(&mut self) -> (res: Result<(), ErrorBd>)
        requires
            !old(self).confirmada(),
        ensures
            final(self).vista() == old(self).vista(),
            res is Ok ==> final(self).confirmada() && final(self).persistida() == final(self).vista() && final(self).fallo()
                == old(self).fallo(),
            res is Err ==> tg_err(*old(self), *final(self)),
    {
        unimplemented!("K2 (paso b)")
    }
}

} // verus!
