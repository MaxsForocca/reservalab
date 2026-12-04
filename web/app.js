// Interfaz mínima de ReservaLab (K11). Sin frameworks. Las reglas las decide el servidor (flujos verificados);
// aquí solo se muestran sus respuestas.
"use strict";

const $ = (sel) => document.querySelector(sel);
let sesion = JSON.parse(sessionStorage.getItem("reservalab") || "null");

function mostrar(texto, tipo) {
  const m = $("#mensaje");
  m.textContent = texto;
  m.className = tipo;
  m.hidden = false;
}

async function api(metodo, ruta, cuerpo) {
  const opciones = { method: metodo, headers: {} };
  if (sesion) opciones.headers.authorization = "Bearer " + sesion.token;
  if (cuerpo !== undefined) {
    opciones.headers["content-type"] = "application/json";
    opciones.body = JSON.stringify(cuerpo);
  }
  const resp = await fetch(ruta, opciones);
  const datos = await resp.json().catch(() => null);
  if (resp.status === 401 && ruta !== "/login") salir();
  return { status: resp.status, datos };
}

// Minutos UTC desde epoch <-> fecha local.
const aMinutos = (valor) => Math.floor(new Date(valor).getTime() / 60000);
const aTexto = (min) => new Date(min * 60000).toLocaleString();

function pintarSesion() {
  $("#vista-login").hidden = !!sesion;
  $("#vista-app").hidden = !sesion;
  $("#sesion").hidden = !sesion;
  if (sesion) $("#quien").textContent = `${sesion.nombre} (${sesion.rol})`;
}

function salir() {
  sesion = null;
  sessionStorage.removeItem("reservalab");
  pintarSesion();
}

async function cargar() {
  const [rec, res] = await Promise.all([api("GET", "/recursos"), api("GET", "/reservas")]);
  if (rec.status !== 200 || res.status !== 200) return;
  const sel = $("#recursos");
  const elegido = sel.value;
  sel.replaceChildren(...rec.datos.map((r) => new Option(r.nombre, r.id)));
  if (elegido) sel.value = elegido;

  const filas = res.datos.map((r) => {
    const tr = document.createElement("tr");
    if (r.cancelada) tr.className = "cancelada";
    for (const v of [r.id, r.recurso_nombre, r.usuario_nombre, aTexto(r.inicio), aTexto(r.fin), r.cancelada ? "Cancelada" : "Activa"]) {
      const td = document.createElement("td");
      td.textContent = v;
      tr.append(td);
    }
    const td = document.createElement("td");
    if (!r.cancelada) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "secundario";
      b.textContent = "Cancelar";
      b.onclick = () => cancelar(r.id);
      td.append(b);
    }
    tr.append(td);
    return tr;
  });
  $("#reservas").replaceChildren(...filas);
}

async function cancelar(id) {
  const { status, datos } = await api("DELETE", `/reservas/${id}`);
  if (status === 204) mostrar(`Reserva #${id} cancelada.`, "ok");
  else mostrar(`No se pudo cancelar (${status}): ${datos?.error ?? "error"}`, "error");
  cargar();
}

$("#form-login").addEventListener("submit", async (e) => {
  e.preventDefault();
  const f = new FormData(e.target);
  const nombre = f.get("nombre");
  const { status, datos } = await api("POST", "/login", { nombre, clave: f.get("clave") });
  if (status !== 200) return mostrar("Usuario o clave incorrectos.", "error");
  sesion = { token: datos.token, rol: datos.rol, nombre };
  sessionStorage.setItem("reservalab", JSON.stringify(sesion));
  $("#mensaje").hidden = true;
  pintarSesion();
  cargar();
});

$("#form-reserva").addEventListener("submit", async (e) => {
  e.preventDefault();
  const f = new FormData(e.target);
  const cuerpo = { recurso: Number(f.get("recurso")), inicio: aMinutos(f.get("inicio")), fin: aMinutos(f.get("fin")) };
  const { status, datos } = await api("POST", "/reservas", cuerpo);
  if (status === 201) mostrar(`Reserva #${datos.id} creada.`, "ok");
  else mostrar(`Rechazada (${status}): ${datos?.error ?? "error"}`, "error");
  cargar();
});

$("#salir").addEventListener("click", salir);

pintarSesion();
if (sesion) cargar();
