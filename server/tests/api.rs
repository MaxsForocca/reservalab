//! K10: pruebas de endpoints (T4, T5, T6, T9, T11; D14, D16, D17, D19, D20). BD temporal por prueba, sin seed.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use reservalab_server::{app, emitir_token, Estado};
use reservalab_verified::tcb::{crear_esquema, reloj_ahora};
use serde_json::{json, Value};
use tower::ServiceExt;

const SECRETO: &[u8] = b"secreto-de-prueba";
const ADMIN: u64 = 1;
const ANA: u64 = 2;
const LUIS: u64 = 3;

struct Prueba {
    _dir: tempfile::TempDir,
    ruta: String,
}

impl Prueba {
    fn nueva() -> Prueba {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("api.db").to_str().unwrap().to_string();
        crear_esquema(&ruta).unwrap();
        let c = rusqlite::Connection::open(&ruta).unwrap();
        for (id, nombre, rol) in [(ADMIN, "admin", "admin"), (ANA, "ana", "estudiante"), (LUIS, "luis", "estudiante")] {
            let hash = bcrypt::hash(format!("{nombre}123"), 4).unwrap();
            c.execute("INSERT INTO usuarios VALUES (?1,?2,?3,?4)", rusqlite::params![id as i64, nombre, hash, rol])
                .unwrap();
        }
        c.execute_batch("INSERT INTO recursos VALUES (1,'Sala 1'),(2,'Sala 2');").unwrap();
        Prueba { _dir: dir, ruta }
    }

    async fn pedir(&self, metodo: &str, uri: &str, token: Option<&str>, cuerpo: Option<Value>) -> (StatusCode, Value) {
        let mut req = Request::builder().method(metodo).uri(uri);
        if let Some(t) = token {
            req = req.header("authorization", format!("Bearer {t}"));
        }
        let req = match cuerpo {
            Some(c) => req.header("content-type", "application/json").body(Body::from(c.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let estado = Estado { ruta_bd: self.ruta.clone(), secreto: SECRETO.to_vec() };
        let resp = app(estado).oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    fn filas(&self) -> Vec<(i64, i64, bool)> {
        let c = rusqlite::Connection::open(&self.ruta).unwrap();
        let mut st = c.prepare("SELECT id, usuario, cancelada FROM reservas ORDER BY id").unwrap();
        st.query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?))).unwrap().map(|r| r.unwrap()).collect()
    }
}

fn token(usuario: u64, rol: &str) -> String {
    emitir_token(SECRETO, usuario, rol, reloj_ahora() * 60 + 3600)
}

/// Un horario válido: mañana.
fn manana(desplazamiento: u64) -> u64 {
    reloj_ahora() + 1440 + desplazamiento
}

async fn reservar(p: &Prueba, quien: &str, recurso: u64, inicio: u64, fin: u64) -> (StatusCode, Value) {
    p.pedir("POST", "/reservas", Some(quien), Some(json!({ "recurso": recurso, "inicio": inicio, "fin": fin }))).await
}

// --- T4: autenticación ---

#[tokio::test]
async fn t4_login_correcto_devuelve_token_que_sirve() {
    let p = Prueba::nueva();
    let (s, v) = p.pedir("POST", "/login", None, Some(json!({ "nombre": "ana", "clave": "ana123" }))).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["rol"], "estudiante");
    let (s, _) = p.pedir("GET", "/recursos", Some(v["token"].as_str().unwrap()), None).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn t4_login_incorrecto_401() {
    let p = Prueba::nueva();
    let (s, _) = p.pedir("POST", "/login", None, Some(json!({ "nombre": "ana", "clave": "mala" }))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = p.pedir("POST", "/login", None, Some(json!({ "nombre": "nadie", "clave": "x" }))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn t4_sin_token_alterado_o_expirado_401() {
    let p = Prueba::nueva();
    assert_eq!(p.pedir("GET", "/reservas", None, None).await.0, StatusCode::UNAUTHORIZED);
    let mut alterado = token(ANA, "estudiante");
    alterado.pop();
    alterado.push('x');
    assert_eq!(p.pedir("GET", "/reservas", Some(&alterado), None).await.0, StatusCode::UNAUTHORIZED);
    let otro_secreto = emitir_token(b"otro", ADMIN, "admin", reloj_ahora() * 60 + 3600);
    assert_eq!(p.pedir("GET", "/reservas", Some(&otro_secreto), None).await.0, StatusCode::UNAUTHORIZED);
    let expirado = emitir_token(SECRETO, ANA, "estudiante", reloj_ahora() * 60 - 10);
    assert_eq!(p.pedir("GET", "/reservas", Some(&expirado), None).await.0, StatusCode::UNAUTHORIZED);
}

// --- T5 + D14: el usuario sale del token ---

#[tokio::test]
async fn d14_el_usuario_del_cuerpo_se_ignora() {
    let p = Prueba::nueva();
    let cuerpo = json!({ "recurso": 1, "inicio": manana(0), "fin": manana(60), "usuario": LUIS });
    let (s, _) = p.pedir("POST", "/reservas", Some(&token(ANA, "estudiante")), Some(cuerpo)).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(p.filas()[0].1, ANA as i64);
}

// --- T5 + D20: rango i64 ---

#[tokio::test]
async fn d20_valores_mayores_que_i64_max_dan_400_sin_filas() {
    let p = Prueba::nueva();
    let t = token(ANA, "estudiante");
    let grande = i64::MAX as u64 + 1;
    assert_eq!(reservar(&p, &t, grande, manana(0), manana(60)).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(reservar(&p, &t, 1, grande, grande + 60).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(reservar(&p, &t, 1, manana(0), u64::MAX).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(p.pedir("DELETE", &format!("/reservas/{grande}"), Some(&t), None).await.0, StatusCode::BAD_REQUEST);
    assert!(p.filas().is_empty());
}

#[tokio::test]
async fn t5_cuerpo_mal_formado_o_negativo_400() {
    let p = Prueba::nueva();
    let t = token(ANA, "estudiante");
    let (s, _) = p.pedir("POST", "/reservas", Some(&t), Some(json!({ "recurso": 1, "inicio": -5, "fin": 10 }))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = p.pedir("POST", "/reservas", Some(&t), Some(json!({ "recurso": 1 }))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(p.pedir("DELETE", "/reservas/abc", Some(&t), None).await.0, StatusCode::BAD_REQUEST);
}

// --- T6 + D9: el reloj real se usa como `ahora` ---

#[tokio::test]
async fn t6_reserva_en_el_pasado_400() {
    let p = Prueba::nueva();
    let ahora = reloj_ahora();
    let (s, _) = reservar(&p, &token(ANA, "estudiante"), 1, ahora - 60, ahora + 30).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(p.filas().is_empty());
}

// --- Reglas a través de la API (camino completo) ---

#[tokio::test]
async fn reglas_horario_invalido_400_y_solapamiento_409() {
    let p = Prueba::nueva();
    let t = token(ANA, "estudiante");
    assert_eq!(reservar(&p, &t, 1, manana(60), manana(60)).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(reservar(&p, &t, 1, manana(0), manana(241)).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(reservar(&p, &t, 1, manana(0), manana(60)).await.0, StatusCode::CREATED);
    // D10: el admin también respeta el solapamiento.
    let (s, v) = reservar(&p, &token(ADMIN, "admin"), 1, manana(30), manana(90)).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(v["error"].is_string());
    // D1: contigua sí; D3: otro recurso sí.
    assert_eq!(reservar(&p, &t, 1, manana(60), manana(120)).await.0, StatusCode::CREATED);
    assert_eq!(reservar(&p, &t, 2, manana(0), manana(60)).await.0, StatusCode::CREATED);
    assert_eq!(p.filas().len(), 3);
}

// --- T9 + D16 + D19: recurso inexistente ---

#[tokio::test]
async fn t9_recurso_inexistente_404_incluso_con_horario_invalido() {
    let p = Prueba::nueva();
    let t = token(ANA, "estudiante");
    assert_eq!(reservar(&p, &t, 99, manana(0), manana(60)).await.0, StatusCode::NOT_FOUND);
    assert_eq!(reservar(&p, &t, 99, manana(60), manana(0)).await.0, StatusCode::NOT_FOUND);
    assert!(p.filas().is_empty());
}

// --- Cancelar: D5, D13, D17, D18 ---

#[tokio::test]
async fn cancelar_codigos_403_404_409_y_204() {
    let p = Prueba::nueva();
    let ana = token(ANA, "estudiante");
    let luis = token(LUIS, "estudiante");
    let admin = token(ADMIN, "admin");
    let (_, v) = reservar(&p, &ana, 1, manana(0), manana(60)).await;
    let id = v["id"].as_u64().unwrap();
    let uri = format!("/reservas/{id}");
    assert_eq!(p.pedir("DELETE", "/reservas/999", Some(&ana), None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(p.pedir("DELETE", &uri, Some(&luis), None).await.0, StatusCode::FORBIDDEN);
    assert_eq!(p.pedir("DELETE", &uri, Some(&ana), None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(p.pedir("DELETE", &uri, Some(&ana), None).await.0, StatusCode::CONFLICT);
    assert_eq!(p.pedir("DELETE", &uri, Some(&admin), None).await.0, StatusCode::CONFLICT);
    // D18: un tercero sobre una cancelada recibe 403, no 409.
    assert_eq!(p.pedir("DELETE", &uri, Some(&luis), None).await.0, StatusCode::FORBIDDEN);
    // D11: no se borra, se marca.
    assert_eq!(p.filas(), vec![(id as i64, ANA as i64, true)]);
}

#[tokio::test]
async fn d5_admin_cancela_la_de_otro_y_la_cancelada_libera_el_horario() {
    let p = Prueba::nueva();
    let ana = token(ANA, "estudiante");
    let (_, v) = reservar(&p, &ana, 1, manana(0), manana(60)).await;
    let id = v["id"].as_u64().unwrap();
    assert_eq!(p.pedir("DELETE", &format!("/reservas/{id}"), Some(&token(ADMIN, "admin")), None).await.0, StatusCode::NO_CONTENT);
    // D12
    assert_eq!(reservar(&p, &token(LUIS, "estudiante"), 1, manana(0), manana(60)).await.0, StatusCode::CREATED);
}

// --- T11: camino feliz nunca da 500 con la BD sana, también con valores extremos ---

#[tokio::test]
async fn t11_camino_feliz_2xx_con_valores_extremos() {
    let p = Prueba::nueva();
    let t = token(ANA, "estudiante");
    let max = i64::MAX as u64;
    let (s, v) = reservar(&p, &t, 1, max - 240, max).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, lista) = p.pedir("GET", "/reservas", Some(&t), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(lista.as_array().unwrap().len(), 1);
    assert_eq!(p.pedir("GET", "/recursos", Some(&t), None).await.0, StatusCode::OK);
    let id = v["id"].as_u64().unwrap();
    assert_eq!(p.pedir("DELETE", &format!("/reservas/{id}"), Some(&t), None).await.0, StatusCode::NO_CONTENT);
}

// --- T3 a través de la API: peticiones concurrentes ---

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn t3_dos_peticiones_concurrentes_que_se_solapan_solo_una_201() {
    let p = Prueba::nueva();
    let (ta, tl) = (token(ANA, "estudiante"), token(LUIS, "estudiante"));
    let (a, b) = tokio::join!(
        reservar(&p, &ta, 1, manana(0), manana(60)),
        reservar(&p, &tl, 1, manana(30), manana(90)),
    );
    let mut cods = [a.0, b.0];
    cods.sort();
    assert_eq!(cods, [StatusCode::CREATED, StatusCode::CONFLICT]);
    assert_eq!(p.filas().len(), 1);
}

// --- T10 por HTTP: un COMMIT fallido da 500 y no deja fila ---

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t10_commit_fallido_500_sin_fila() {
    let p = Prueba::nueva();
    // Un lector con transacción abierta impide el COMMIT (SQLITE_BUSY tras la espera de T3).
    let lector = rusqlite::Connection::open(&p.ruta).unwrap();
    lector.execute_batch("BEGIN; SELECT count(*) FROM reservas;").unwrap();
    let (s, _) = reservar(&p, &token(ANA, "estudiante"), 1, manana(0), manana(60)).await;
    assert_eq!(s, StatusCode::INTERNAL_SERVER_ERROR);
    lector.execute_batch("COMMIT").unwrap();
    assert!(p.filas().is_empty());
}

// --- T4/T11: un token con usuario fuera de i64 es inválido ---

#[tokio::test]
async fn t11_token_con_usuario_fuera_de_i64_401() {
    let p = Prueba::nueva();
    let t = token(i64::MAX as u64 + 1, "estudiante");
    assert_eq!(reservar(&p, &t, 1, manana(0), manana(60)).await.0, StatusCode::UNAUTHORIZED);
    assert!(p.filas().is_empty());
}
