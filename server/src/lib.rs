//! API REST de ReservaLab (K8). Código **no verificado**: solo desempaqueta la petición, autentica (T4),
//! valida el rango `i64` (T5, D20), comprueba el recurso (T9, D16, D19) y llama a los flujos verificados.
//! La regla de negocio (solapamiento, autorización) vive únicamente en `reservalab-verified`.

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use reservalab_verified::flujos::{flujo_cancelar, flujo_reservar};
use reservalab_verified::spec::{ErrorCancelar, ErrorReserva, Rol};
use reservalab_verified::tcb::{abrir, reloj_ahora};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

/// Vigencia del token, en segundos.
pub const VIGENCIA_TOKEN_S: u64 = 8 * 3600;

pub struct Estado {
    pub ruta_bd: String,
    pub secreto: Vec<u8>,
}

type Compartido = Arc<Estado>;

pub fn app(estado: Estado) -> Router {
    let web = concat!(env!("CARGO_MANIFEST_DIR"), "/../web");
    Router::new()
        .route("/login", post(login))
        .route("/recursos", get(listar_recursos))
        .route("/reservas", get(listar_reservas).post(crear_reserva))
        .route("/reservas/{id}", delete(cancelar_reserva))
        .fallback_service(tower_http::services::ServeDir::new(web))
        .with_state(Arc::new(estado))
}

// ---------------------------------------------------------------------------
// Errores HTTP
// ---------------------------------------------------------------------------

pub struct ErrorHttp(StatusCode, &'static str);

impl IntoResponse for ErrorHttp {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

fn error_interno() -> ErrorHttp {
    ErrorHttp(StatusCode::INTERNAL_SERVER_ERROR, "error interno de la base de datos")
}

/// Ejecuta trabajo síncrono (rusqlite y flujos verificados) fuera del hilo asíncrono.
async fn bloqueante<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, ErrorHttp> {
    tokio::task::spawn_blocking(f).await.map_err(|_| error_interno())
}

// ---------------------------------------------------------------------------
// T4: autenticación (bcrypt + JWT)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: u64,
    pub rol: String,
    pub exp: u64,
}

struct Autenticado {
    usuario: u64,
    admin: bool,
}

impl Autenticado {
    fn rol(&self) -> Rol {
        if self.admin { Rol::Admin } else { Rol::Estudiante }
    }
}

fn autenticar(headers: &HeaderMap, estado: &Estado) -> Result<Autenticado, ErrorHttp> {
    let no = ErrorHttp(StatusCode::UNAUTHORIZED, "token ausente o inválido");
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| ErrorHttp(no.0, no.1))?;
    let mut validacion = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    validacion.leeway = 0;
    let clave = jsonwebtoken::DecodingKey::from_secret(&estado.secreto).map_err(|_| error_interno())?;
    let datos = jsonwebtoken::decode::<Claims>(token, &clave, &validacion).map_err(|_| ErrorHttp(no.0, no.1))?;
    // T11: un id fuera de `i64` no puede estar en la BD; se trata como token inválido.
    if datos.claims.sub > i64::MAX as u64 {
        return Err(no);
    }
    match datos.claims.rol.as_str() {
        "admin" => Ok(Autenticado { usuario: datos.claims.sub, admin: true }),
        "estudiante" => Ok(Autenticado { usuario: datos.claims.sub, admin: false }),
        _ => Err(no),
    }
}

pub fn emitir_token(secreto: &[u8], usuario: u64, rol: &str, exp: u64) -> String {
    let claims = Claims { sub: usuario, rol: rol.to_string(), exp };
    let clave = jsonwebtoken::EncodingKey::from_secret(secreto).expect("clave de firma");
    jsonwebtoken::encode(&jsonwebtoken::Header::default(), &claims, &clave).expect("firmar token")
}

fn ahora_segundos() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[derive(Deserialize)]
struct CuerpoLogin {
    nombre: String,
    clave: String,
}

async fn login(
    State(estado): State<Compartido>,
    cuerpo: Result<Json<CuerpoLogin>, JsonRejection>,
) -> Result<Json<serde_json::Value>, ErrorHttp> {
    let Json(c) = cuerpo.map_err(|_| ErrorHttp(StatusCode::BAD_REQUEST, "cuerpo JSON inválido"))?;
    let ruta = estado.ruta_bd.clone();
    let fila = bloqueante(move || -> rusqlite::Result<Option<(i64, String, String)>> {
        use rusqlite::OptionalExtension;
        rusqlite::Connection::open(ruta)?
            .query_row("SELECT id, hash, rol FROM usuarios WHERE nombre = ?1", [&c.nombre], |f| {
                Ok((f.get::<_, i64>(0)?, f.get::<_, String>(1)?, f.get::<_, String>(2)?))
            })
            .optional()
            .map(|o| o.filter(|(_, hash, _)| bcrypt::verify(&c.clave, hash).unwrap_or(false)))
    })
    .await?
    .map_err(|_| error_interno())?;
    let Some((id, _, rol)) = fila else {
        return Err(ErrorHttp(StatusCode::UNAUTHORIZED, "usuario o clave incorrectos"));
    };
    let token = emitir_token(&estado.secreto, id as u64, &rol, ahora_segundos() + VIGENCIA_TOKEN_S);
    Ok(Json(json!({ "token": token, "usuario": id, "rol": rol })))
}

// ---------------------------------------------------------------------------
// Lecturas (sin reglas de negocio)
// ---------------------------------------------------------------------------

async fn listar_recursos(
    State(estado): State<Compartido>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ErrorHttp> {
    autenticar(&headers, &estado)?;
    let ruta = estado.ruta_bd.clone();
    let filas = bloqueante(move || -> rusqlite::Result<Vec<serde_json::Value>> {
        let c = rusqlite::Connection::open(ruta)?;
        let mut st = c.prepare("SELECT id, nombre FROM recursos ORDER BY id")?;
        let it = st.query_map([], |f| Ok(json!({ "id": f.get::<_, i64>(0)?, "nombre": f.get::<_, String>(1)? })))?;
        it.collect()
    })
    .await?
    .map_err(|_| error_interno())?;
    Ok(Json(json!(filas)))
}

async fn listar_reservas(
    State(estado): State<Compartido>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ErrorHttp> {
    autenticar(&headers, &estado)?;
    let ruta = estado.ruta_bd.clone();
    let filas = bloqueante(move || -> rusqlite::Result<Vec<serde_json::Value>> {
        let c = rusqlite::Connection::open(ruta)?;
        let mut st = c.prepare(
            "SELECT r.id, r.recurso, rc.nombre, r.usuario, u.nombre, r.inicio, r.fin, r.cancelada
             FROM reservas r JOIN recursos rc ON rc.id = r.recurso JOIN usuarios u ON u.id = r.usuario
             ORDER BY r.inicio, r.id",
        )?;
        let it = st.query_map([], |f| {
            Ok(json!({
                "id": f.get::<_, i64>(0)?, "recurso": f.get::<_, i64>(1)?, "recurso_nombre": f.get::<_, String>(2)?,
                "usuario": f.get::<_, i64>(3)?, "usuario_nombre": f.get::<_, String>(4)?,
                "inicio": f.get::<_, i64>(5)?, "fin": f.get::<_, i64>(6)?, "cancelada": f.get::<_, bool>(7)?,
            }))
        })?;
        it.collect()
    })
    .await?
    .map_err(|_| error_interno())?;
    Ok(Json(json!(filas)))
}

// ---------------------------------------------------------------------------
// POST /reservas: T5 -> T9 -> T6 -> flujo_reservar
// ---------------------------------------------------------------------------

/// T5 + D14: no hay campo `usuario`; serde ignora cualquier `usuario` que venga en el JSON.
#[derive(Deserialize)]
struct CuerpoReserva {
    recurso: u64,
    inicio: u64,
    fin: u64,
}

const MAX_I64: u64 = i64::MAX as u64;

enum ResultadoReservar {
    Creada(u64),
    RecursoNoExiste,
    Rechazo(ErrorReserva),
    FalloAbrir,
}

async fn crear_reserva(
    State(estado): State<Compartido>,
    headers: HeaderMap,
    cuerpo: Result<Json<CuerpoReserva>, JsonRejection>,
) -> Result<(StatusCode, Json<serde_json::Value>), ErrorHttp> {
    let quien = autenticar(&headers, &estado)?;
    let Json(c) = cuerpo.map_err(|_| ErrorHttp(StatusCode::BAD_REQUEST, "cuerpo JSON inválido"))?;
    // D20: fuera del rango de SQLite -> 400 antes de abrir la transacción.
    if c.recurso > MAX_I64 || c.inicio > MAX_I64 || c.fin > MAX_I64 {
        return Err(ErrorHttp(StatusCode::BAD_REQUEST, "valor fuera de rango"));
    }
    let ruta = estado.ruta_bd.clone();
    let usuario = quien.usuario; // D14: siempre del token.
    let r = bloqueante(move || {
        let Ok(mut bd) = abrir(&ruta) else { return ResultadoReservar::FalloAbrir };
        // T9 + D19: el recurso se comprueba antes que el horario, sobre el mismo `Bd`.
        match bd.recurso_existe(c.recurso) {
            Err(_) => return ResultadoReservar::FalloAbrir,
            Ok(false) => return ResultadoReservar::RecursoNoExiste,
            Ok(true) => {},
        }
        let ahora = reloj_ahora(); // T6
        match flujo_reservar(&mut bd, usuario, c.recurso, c.inicio, c.fin, ahora) {
            Ok(id) => ResultadoReservar::Creada(id),
            Err(e) => ResultadoReservar::Rechazo(e),
        }
    })
    .await?;
    match r {
        ResultadoReservar::Creada(id) => Ok((StatusCode::CREATED, Json(json!({ "id": id })))),
        ResultadoReservar::RecursoNoExiste => Err(ErrorHttp(StatusCode::NOT_FOUND, "el recurso no existe")),
        ResultadoReservar::Rechazo(ErrorReserva::Invalida) => Err(ErrorHttp(
            StatusCode::BAD_REQUEST,
            "horario inválido: debe empezar ahora o después, durar más de 0 y como máximo 240 minutos",
        )),
        ResultadoReservar::Rechazo(ErrorReserva::Conflicto) => {
            Err(ErrorHttp(StatusCode::CONFLICT, "se cruza con otra reserva del mismo recurso"))
        },
        ResultadoReservar::Rechazo(ErrorReserva::FalloBd) | ResultadoReservar::FalloAbrir => Err(error_interno()),
    }
}

// ---------------------------------------------------------------------------
// DELETE /reservas/{id}: T5 -> flujo_cancelar
// ---------------------------------------------------------------------------

async fn cancelar_reserva(
    State(estado): State<Compartido>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, ErrorHttp> {
    let quien = autenticar(&headers, &estado)?;
    let id: u64 = id.parse().map_err(|_| ErrorHttp(StatusCode::BAD_REQUEST, "id inválido"))?;
    if id > MAX_I64 {
        return Err(ErrorHttp(StatusCode::BAD_REQUEST, "valor fuera de rango"));
    }
    let ruta = estado.ruta_bd.clone();
    let r = bloqueante(move || {
        let Ok(mut bd) = abrir(&ruta) else { return Err(ErrorCancelar::FalloBd) };
        flujo_cancelar(&mut bd, &quien.rol(), quien.usuario, id)
    })
    .await?;
    match r {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(ErrorCancelar::NoExiste) => Err(ErrorHttp(StatusCode::NOT_FOUND, "la reserva no existe")),
        Err(ErrorCancelar::NoAutorizado) => {
            Err(ErrorHttp(StatusCode::FORBIDDEN, "solo el dueño o un administrador pueden cancelar"))
        },
        Err(ErrorCancelar::YaCancelada) => Err(ErrorHttp(StatusCode::CONFLICT, "la reserva ya estaba cancelada")),
        Err(ErrorCancelar::FalloBd) => Err(error_interno()),
    }
}
