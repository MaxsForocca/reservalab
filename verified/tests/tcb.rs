//! K7: evidencia empírica de los supuestos de `tcb.rs` (T0–T3, T6–T8, T10, T11). BD temporal por prueba.

use reservalab_verified::flujos::{flujo_cancelar, flujo_reservar};
use reservalab_verified::spec::{ErrorReserva, Reserva, Rol};
use reservalab_verified::tcb::{abrir, crear_esquema, reloj_ahora, Bd};
use rusqlite::Connection;

struct Prueba {
    _dir: tempfile::TempDir,
    ruta: String,
}

/// BD con usuarios 1 y 2 y recursos 1 y 2.
fn bd_temporal() -> Prueba {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("t.db").to_str().unwrap().to_string();
    crear_esquema(&ruta).unwrap();
    Connection::open(&ruta)
        .unwrap()
        .execute_batch(
            "INSERT INTO usuarios VALUES (1,'a','x','estudiante'),(2,'b','x','estudiante');
             INSERT INTO recursos VALUES (1,'Sala 1'),(2,'Sala 2');",
        )
        .unwrap();
    Prueba { _dir: dir, ruta }
}

fn insertar_directo(ruta: &str, recurso: i64, usuario: i64, inicio: i64, fin: i64, cancelada: bool) -> u64 {
    let c = Connection::open(ruta).unwrap();
    c.execute(
        "INSERT INTO reservas (recurso, usuario, inicio, fin, cancelada) VALUES (?1,?2,?3,?4,?5)",
        rusqlite::params![recurso, usuario, inicio, fin, cancelada],
    )
    .unwrap();
    c.last_insert_rowid() as u64
}

/// Tabla leída desde OTRA conexión (lo persistido), con `ORDER BY id`.
fn tabla(ruta: &str) -> Vec<(u64, u64, u64, u64, u64, bool)> {
    let c = Connection::open(ruta).unwrap();
    let mut st = c.prepare("SELECT id, recurso, usuario, inicio, fin, cancelada FROM reservas ORDER BY id").unwrap();
    st.query_map([], |f| {
        Ok((
            f.get::<_, i64>(0)? as u64,
            f.get::<_, i64>(1)? as u64,
            f.get::<_, i64>(2)? as u64,
            f.get::<_, i64>(3)? as u64,
            f.get::<_, i64>(4)? as u64,
            f.get(5)?,
        ))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn tupla(r: &Reserva) -> (u64, u64, u64, u64, u64, bool) {
    (r.id, r.recurso, r.usuario, r.inicio, r.fin, r.cancelada)
}

fn txt(r: &Result<u64, ErrorReserva>) -> &'static str {
    match r {
        Ok(_) => "Ok",
        Err(ErrorReserva::Invalida) => "Invalida",
        Err(ErrorReserva::Conflicto) => "Conflicto",
        Err(ErrorReserva::FalloBd) => "FalloBd",
    }
}

fn abrir_ok(ruta: &str) -> Bd {
    abrir(ruta).unwrap()
}

// --- T0 ---

#[test]
fn t0_abrir_con_bd_bloqueada_da_err() {
    let p = bd_temporal();
    let otra = Connection::open(&p.ruta).unwrap();
    otra.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert!(abrir(&p.ruta).is_err());
}

#[test]
fn t0_un_id_duplicado_lo_rechaza_sqlite() {
    let p = bd_temporal();
    let id = insertar_directo(&p.ruta, 1, 1, 10, 20, false);
    let c = Connection::open(&p.ruta).unwrap();
    assert!(c.execute("INSERT INTO reservas VALUES (?1, 1, 1, 30, 40, 0)", [id as i64]).is_err());
}

// --- T1 ---

#[test]
fn t1_devuelve_exactamente_las_filas_del_recurso_incluidas_canceladas() {
    let p = bd_temporal();
    insertar_directo(&p.ruta, 1, 1, 10, 20, false);
    insertar_directo(&p.ruta, 2, 1, 10, 20, false);
    insertar_directo(&p.ruta, 1, 2, 30, 40, true);
    let mut bd = abrir_ok(&p.ruta);
    let xs: Vec<_> = bd.reservas_del_recurso(1).unwrap().iter().map(tupla).collect();
    let esperado: Vec<_> = tabla(&p.ruta).into_iter().filter(|t| t.1 == 1).collect();
    assert_eq!(xs, esperado);
    assert!(xs.iter().any(|t| t.5), "la cancelada debe venir con cancelada = true");
}

#[test]
fn t1_bd_vacia_y_recurso_fuera_de_i64() {
    let p = bd_temporal();
    let mut bd = abrir_ok(&p.ruta);
    assert!(bd.reservas_del_recurso(1).unwrap().is_empty());
    assert!(bd.reservas_del_recurso(u64::MAX).unwrap().is_empty());
}

// --- T2 ---

#[test]
fn t2_la_fila_leida_es_la_insertada_y_el_id_es_nuevo() {
    let p = bd_temporal();
    let previo = insertar_directo(&p.ruta, 1, 1, 10, 20, false);
    let mut bd = abrir_ok(&p.ruta);
    let id = bd.insertar(2, 2, 100, 160).unwrap();
    assert_ne!(id, previo);
    bd.confirmar().unwrap();
    drop(bd);
    assert_eq!(tabla(&p.ruta), vec![(previo, 1, 1, 10, 20, false), (id, 2, 2, 100, 160, false)]);
}

// --- T3 ---

#[test]
fn t3_sin_commit_el_drop_revierte() {
    let p = bd_temporal();
    let mut bd = abrir_ok(&p.ruta);
    bd.insertar(1, 1, 10, 20).unwrap();
    drop(bd);
    assert!(tabla(&p.ruta).is_empty());
}

#[test]
fn t3_dos_reservas_concurrentes_que_se_solapan_solo_una_se_acepta() {
    for _ in 0..5 {
        let p = bd_temporal();
        let hilos: Vec<_> = [1u64, 2]
            .into_iter()
            .map(|usuario| {
                let ruta = p.ruta.clone();
                std::thread::spawn(move || {
                    let mut bd = abrir(&ruta).expect("abrir");
                    flujo_reservar(&mut bd, usuario, 1, 100, 160, 0)
                })
            })
            .collect();
        let res: Vec<_> = hilos.into_iter().map(|h| h.join().unwrap()).collect();
        let t: Vec<_> = res.iter().map(txt).collect();
        assert_eq!(res.iter().filter(|r| r.is_ok()).count(), 1, "{t:?}");
        assert!(res.iter().any(|r| matches!(r, Err(ErrorReserva::Conflicto))));
        assert_eq!(tabla(&p.ruta).len(), 1);
    }
}

#[test]
fn t3_un_fallo_forzado_no_deja_filas() {
    let p = bd_temporal();
    // Otra conexión con una lectura abierta impide el COMMIT (SQLITE_BUSY tras la espera).
    let lector = Connection::open(&p.ruta).unwrap();
    lector.execute_batch("BEGIN; SELECT count(*) FROM reservas;").unwrap();
    let mut bd = abrir_ok(&p.ruta);
    let res = flujo_reservar(&mut bd, 1, 1, 100, 160, 0);
    assert_eq!(txt(&res), "FalloBd");
    drop(bd);
    lector.execute_batch("COMMIT").unwrap();
    assert!(tabla(&p.ruta).is_empty());
}

// --- T6 ---

#[test]
fn t6_reloj_difiere_de_systemtime_en_a_lo_sumo_un_minuto() {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() / 60;
    assert!(reloj_ahora().abs_diff(s) <= 1);
}

// --- T7 ---

#[test]
fn t7_obtener_existente_inexistente_cancelada_y_fuera_de_i64() {
    let p = bd_temporal();
    let a = insertar_directo(&p.ruta, 1, 1, 10, 20, false);
    let b = insertar_directo(&p.ruta, 1, 2, 30, 40, true);
    let mut bd = abrir_ok(&p.ruta);
    assert_eq!(tupla(&bd.obtener_reserva(a).unwrap().unwrap()), (a, 1, 1, 10, 20, false));
    assert_eq!(tupla(&bd.obtener_reserva(b).unwrap().unwrap()), (b, 1, 2, 30, 40, true));
    assert!(bd.obtener_reserva(999).unwrap().is_none());
    assert!(bd.obtener_reserva(u64::MAX).unwrap().is_none());
}

// --- T8 ---

#[test]
fn t8_marcar_cancelada_solo_cambia_esa_fila() {
    let p = bd_temporal();
    let a = insertar_directo(&p.ruta, 1, 1, 10, 20, false);
    let b = insertar_directo(&p.ruta, 1, 2, 30, 40, false);
    let antes = tabla(&p.ruta);
    let mut bd = abrir_ok(&p.ruta);
    bd.marcar_cancelada(a).unwrap();
    bd.confirmar().unwrap();
    drop(bd);
    let despues = tabla(&p.ruta);
    assert_eq!(despues[0], (a, 1, 1, 10, 20, true));
    assert_eq!(despues[1], antes[1]);
    assert_eq!(despues[1].0, b);
}

// --- T10 ---

#[test]
fn t10_commit_normal_lo_ve_otra_conexion() {
    let p = bd_temporal();
    let mut bd = abrir_ok(&p.ruta);
    let Ok(id) = flujo_reservar(&mut bd, 1, 1, 100, 160, 0) else { panic!("rechazada") };
    // Sin soltar `bd`: el COMMIT ya hizo visible la fila.
    assert_eq!(tabla(&p.ruta), vec![(id, 1, 1, 100, 160, false)]);
}

// --- T9: recurso_existe ---

#[test]
fn t9_recurso_existe() {
    let p = bd_temporal();
    let mut bd = abrir_ok(&p.ruta);
    assert!(bd.recurso_existe(1).unwrap());
    assert!(!bd.recurso_existe(99).unwrap());
    assert!(!bd.recurso_existe(u64::MAX).unwrap());
}

// --- T11: con la BD sana, los flujos no devuelven FalloBd ---

#[test]
fn t11_flujos_sin_fallo_con_bd_sana_y_valores_extremos() {
    let p = bd_temporal();
    let max = i64::MAX as u64;
    let mut bd = abrir_ok(&p.ruta);
    let Ok(id) = flujo_reservar(&mut bd, 1, 1, max - 240, max, 0) else { panic!("rechazada") };
    drop(bd);
    let mut bd = abrir_ok(&p.ruta);
    assert!(flujo_cancelar(&mut bd, &Rol::Estudiante, 1, id).is_ok());
    drop(bd);
    let mut bd = abrir_ok(&p.ruta);
    assert!(flujo_cancelar(&mut bd, &Rol::Admin, 2, u64::MAX).is_err_and(|e| matches!(
        e,
        reservalab_verified::spec::ErrorCancelar::NoExiste
    )));
}
