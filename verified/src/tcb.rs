//! Frontera de confianza (TCB). ÚNICO archivo con supuestos de confianza (CLAUDE.md, regla 3).
//!
//! Cada supuesto tiene su fila en `docs/tcb.md`. Los contratos de aquí NO se demuestran: se asumen y se
//! comprueban empíricamente (K7, K10).
//!
//! Implementación: rusqlite. Cada `Bd` es UNA transacción `BEGIN IMMEDIATE` (T3); sin `COMMIT`, el `Drop`
//! (fuera de `verus!`, no verificado) hace `ROLLBACK`. `crear_esquema` es código auxiliar sin contrato.

use crate::spec::*;
use vstd::prelude::*;

verus! {

/// Error opaco de una operación de `Bd`: un fallo real del motor (T11).
pub struct ErrorBd;

/// T0: una transacción abierta sobre la BD. Contenido opaco para Verus.
#[verifier::external_body]
pub struct Bd {
    conn: rusqlite::Connection,
    confirmada: bool,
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

/// T0: abre una transacción `BEGIN IMMEDIATE` (T3) sobre la BD de `ruta`.
#[verifier::external_body]
pub fn abrir(ruta: &str) -> (res: Result<Bd, ErrorBd>)
    ensures
        res matches Ok(bd) ==> !bd.fallo() && !bd.confirmada() && bd.vista() == bd.persistida() && ids_unicos(
            bd.vista(),
        ),
{
    let r = (|| {
        let conn = rusqlite::Connection::open(ruta)?;
        conn.busy_timeout(std::time::Duration::from_millis(ESPERA_BLOQUEO_MS))?;
        conn.execute_batch("PRAGMA foreign_keys = ON; BEGIN IMMEDIATE")?;
        Ok(Bd { conn, confirmada: false })
    })();
    r.map_err(|e: rusqlite::Error| ErrorBd::registrar("abrir", e))
}

/// T6: minutos UTC desde epoch. Sin `ensures`: que sea la hora real es el supuesto.
#[verifier::external_body]
pub fn reloj_ahora() -> u64 {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    s / 60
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
    /// T9: el recurso existe (clave foránea de `reservas`). Un id fuera de `i64` da `Ok(false)`.
    #[verifier::external_body]
    pub fn recurso_existe(&mut self, recurso: u64) -> (res: Result<bool, ErrorBd>)
        requires
            !old(self).confirmada(),
        ensures
            final(self).vista() == old(self).vista(),
            res is Ok ==> tg_ok(*old(self), *final(self)),
            res is Err ==> tg_err(*old(self), *final(self)),
    {
        let Ok(recurso) = i64::try_from(recurso) else { return Ok(false) };
        self.conn
            .query_row("SELECT EXISTS(SELECT 1 FROM recursos WHERE id = ?1)", [recurso], |f| f.get::<_, bool>(0))
            .map_err(|e| ErrorBd::registrar("recurso_existe", e))
    }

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
        let Ok(recurso) = i64::try_from(recurso) else { return Ok(Vec::new()) };
        let r = (|| {
            let mut st = self.conn.prepare(
                "SELECT id, recurso, usuario, inicio, fin, cancelada FROM reservas WHERE recurso = ?1 ORDER BY id",
            )?;
            let filas = st.query_map([recurso], fila_a_reserva)?;
            filas.collect::<Result<Vec<_>, _>>()
        })();
        r.map_err(|e| ErrorBd::registrar("reservas_del_recurso", e))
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
        let a_i64 = |v: u64| i64::try_from(v).map_err(|_| ErrorBd::registrar("insertar", "valor fuera de i64"));
        let (rc, us, ini, fi) = (a_i64(recurso)?, a_i64(usuario)?, a_i64(inicio)?, a_i64(fin)?);
        self.conn
            .execute(
                "INSERT INTO reservas (recurso, usuario, inicio, fin, cancelada) VALUES (?1, ?2, ?3, ?4, 0)",
                [rc, us, ini, fi],
            )
            .map(|_| self.conn.last_insert_rowid() as u64)
            .map_err(|e| ErrorBd::registrar("insertar", e))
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
        let Ok(id) = i64::try_from(id) else { return Ok(None) };
        use rusqlite::OptionalExtension;
        self.conn
            .query_row(
                "SELECT id, recurso, usuario, inicio, fin, cancelada FROM reservas WHERE id = ?1",
                [id],
                fila_a_reserva,
            )
            .optional()
            .map_err(|e| ErrorBd::registrar("obtener_reserva", e))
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
        let Ok(id) = i64::try_from(id) else { return Ok(()) };
        self.conn
            .execute("UPDATE reservas SET cancelada = 1 WHERE id = ?1", [id])
            .map(|_| ())
            .map_err(|e| ErrorBd::registrar("marcar_cancelada", e))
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
        match self.conn.execute_batch("COMMIT") {
            Ok(()) => {
                self.confirmada = true;
                Ok(())
            },
            Err(e) => Err(ErrorBd::registrar("confirmar", e)),
        }
    }
}

} // verus!

// ---------------------------------------------------------------------------
// Código auxiliar fuera de `verus!` (no verificado; parte de T0 y T3).
// ---------------------------------------------------------------------------

/// Espera máxima ante una BD bloqueada por otra transacción (T3).
pub const ESPERA_BLOQUEO_MS: u64 = 2000;

impl ErrorBd {
    fn registrar(op: &str, e: impl std::fmt::Display) -> ErrorBd {
        eprintln!("[tcb] {op}: {e}");
        ErrorBd
    }
}

impl std::fmt::Debug for ErrorBd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ErrorBd")
    }
}

fn fila_a_reserva(f: &rusqlite::Row<'_>) -> rusqlite::Result<Reserva> {
    Ok(Reserva {
        id: f.get::<_, i64>(0)? as u64,
        recurso: f.get::<_, i64>(1)? as u64,
        usuario: f.get::<_, i64>(2)? as u64,
        inicio: f.get::<_, i64>(3)? as u64,
        fin: f.get::<_, i64>(4)? as u64,
        cancelada: f.get(5)?,
    })
}

/// T3: sin `COMMIT`, la transacción se revierte al soltar el `Bd`.
impl Drop for Bd {
    fn drop(&mut self) {
        if !self.confirmada {
            let _ = self.conn.execute_batch("ROLLBACK");
        }
    }
}

/// Esquema SQL (T0: clave primaria de `reservas`; D16: clave foránea a `recursos`).
pub const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS usuarios (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE,
    hash   TEXT NOT NULL,
    rol    TEXT NOT NULL CHECK (rol IN ('admin', 'estudiante'))
);
CREATE TABLE IF NOT EXISTS recursos (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS reservas (
    id        INTEGER PRIMARY KEY,
    recurso   INTEGER NOT NULL REFERENCES recursos(id),
    usuario   INTEGER NOT NULL REFERENCES usuarios(id),
    inicio    INTEGER NOT NULL,
    fin       INTEGER NOT NULL,
    cancelada INTEGER NOT NULL DEFAULT 0 CHECK (cancelada IN (0, 1))
);
";

/// Crea las tablas si no existen.
pub fn crear_esquema(ruta: &str) -> rusqlite::Result<()> {
    rusqlite::Connection::open(ruta)?.execute_batch(ESQUEMA)
}
