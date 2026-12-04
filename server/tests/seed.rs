//! D7: el seed crea 1 admin, 2 estudiantes, 3 recursos y 3 reservas, con hash bcrypt (no texto plano).

#[test]
fn d7_seed_crea_los_datos_de_demostracion() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("seed.db");
    let ok = std::process::Command::new(env!("CARGO_BIN_EXE_seed")).env("RESERVALAB_BD", &ruta).status().unwrap();
    assert!(ok.success());
    let c = rusqlite::Connection::open(&ruta).unwrap();
    let n = |sql: &str| c.query_row(sql, [], |f| f.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM usuarios WHERE rol = 'admin'"), 1);
    assert_eq!(n("SELECT count(*) FROM usuarios WHERE rol = 'estudiante'"), 2);
    assert_eq!(n("SELECT count(*) FROM recursos"), 3);
    assert_eq!(n("SELECT count(*) FROM reservas WHERE cancelada = 0"), 3);
    assert_eq!(n("SELECT count(*) FROM usuarios WHERE hash LIKE '$2%'"), 3);
    // La reserva que prepara el rechazo: ana en el recurso 1.
    assert_eq!(n("SELECT count(*) FROM reservas r JOIN usuarios u ON u.id = r.usuario WHERE u.nombre = 'ana' AND r.recurso = 1"), 1);
}
