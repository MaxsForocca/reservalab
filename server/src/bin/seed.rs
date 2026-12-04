//! Datos de demostración (D7, K9): `cargo run -p reservalab-server --bin seed`.
//! Borra y crea la BD. Hash bcrypt calculado al ejecutar. Las reservas se crean con el flujo verificado.

use reservalab_verified::flujos::flujo_reservar;
use reservalab_verified::tcb::{abrir, crear_esquema, reloj_ahora};

fn main() {
    let ruta = std::env::var("RESERVALAB_BD").unwrap_or_else(|_| "reservalab.db".into());
    let _ = std::fs::remove_file(&ruta);
    crear_esquema(&ruta).expect("crear esquema");
    let c = rusqlite::Connection::open(&ruta).expect("abrir BD");
    let usuarios = [(1, "admin", "admin123", "admin"), (2, "ana", "ana123", "estudiante"), (3, "luis", "luis123", "estudiante")];
    for (id, nombre, clave, rol) in usuarios {
        let hash = bcrypt::hash(clave, bcrypt::DEFAULT_COST).expect("bcrypt");
        c.execute("INSERT INTO usuarios VALUES (?1, ?2, ?3, ?4)", rusqlite::params![id, nombre, hash, rol]).unwrap();
    }
    for (id, nombre) in [(1, "Laboratorio de Redes"), (2, "Laboratorio de Física"), (3, "Sala de Proyección")] {
        c.execute("INSERT INTO recursos VALUES (?1, ?2)", rusqlite::params![id, nombre]).unwrap();
    }
    drop(c);

    // Mañana a las 14:00 UTC.
    let manana = (reloj_ahora() / 1440 + 1) * 1440 + 14 * 60;
    let reservas = [(2u64, 1u64, manana, manana + 60), (3, 2, manana, manana + 120), (1, 1, manana + 120, manana + 180)];
    for (usuario, recurso, inicio, fin) in reservas {
        let mut bd = abrir(&ruta).expect("abrir transacción");
        if flujo_reservar(&mut bd, usuario, recurso, inicio, fin, reloj_ahora()).is_err() {
            panic!("el seed no pudo crear la reserva {usuario}/{recurso}");
        }
    }
    println!("BD de demostración creada en {ruta}");
    println!("Usuarios: admin/admin123 (admin), ana/ana123, luis/luis123");
    println!("Para ver un rechazo por solapamiento: reservar 'Laboratorio de Redes' mañana 14:30–15:30 UTC (choca con la de ana)");
}
