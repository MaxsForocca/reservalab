//! Servidor de ReservaLab: `cargo run -p reservalab-server` -> http://localhost:3000

use reservalab_server::{app, Estado};
use reservalab_verified::tcb::crear_esquema;

#[tokio::main]
async fn main() {
    let ruta_bd = std::env::var("RESERVALAB_BD").unwrap_or_else(|_| "reservalab.db".into());
    let secreto = std::env::var("RESERVALAB_SECRETO").unwrap_or_else(|_| {
        eprintln!("AVISO: RESERVALAB_SECRETO no definido; se usa un secreto de desarrollo.");
        "secreto-de-desarrollo-reservalab".into()
    });
    crear_esquema(&ruta_bd).expect("crear esquema");
    let oyente = tokio::net::TcpListener::bind("127.0.0.1:3000").await.expect("puerto 3000");
    println!("ReservaLab en http://localhost:3000 (BD: {ruta_bd})");
    axum::serve(oyente, app(Estado { ruta_bd, secreto: secreto.into_bytes() })).await.expect("servidor");
}
