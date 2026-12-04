//! K6: pruebas unitarias de las reglas, derivadas de `docs/intent.md` (no de la implementación).
//! Tiempos en minutos; 600 = 10:00 de un día de referencia.

use reservalab_verified::reglas::{esta_autorizado, puede_cancelar, puede_reservar};
use reservalab_verified::spec::{Reserva, Rol};

const AHORA: u64 = 0;

fn r(id: u64, recurso: u64, usuario: u64, inicio: u64, fin: u64, cancelada: bool) -> Reserva {
    Reserva { id, recurso, usuario, inicio, fin, cancelada }
}

fn nueva(recurso: u64, inicio: u64, fin: u64) -> Reserva {
    r(0, recurso, 1, inicio, fin, false)
}

// --- D1: intervalos semiabiertos ---

#[test]
fn d1_termina_a_las_10_no_choca_con_la_que_empieza_a_las_10() {
    let xs = vec![r(1, 1, 2, 540, 600, false)]; // 9:00–10:00
    assert!(puede_reservar(&nueva(1, 600, 660), &xs, AHORA)); // 10:00–11:00
}

#[test]
fn d1_empieza_cuando_termina_otra_posterior() {
    let xs = vec![r(1, 1, 2, 660, 720, false)]; // 11:00–12:00
    assert!(puede_reservar(&nueva(1, 600, 660), &xs, AHORA));
}

#[test]
fn d1_solapamiento_parcial_se_rechaza() {
    let xs = vec![r(1, 1, 2, 600, 660, false)];
    assert!(!puede_reservar(&nueva(1, 630, 690), &xs, AHORA));
    assert!(!puede_reservar(&nueva(1, 570, 601), &xs, AHORA));
}

#[test]
fn d1_contenida_e_identica_se_rechazan() {
    let xs = vec![r(1, 1, 2, 600, 720, false)];
    assert!(!puede_reservar(&nueva(1, 630, 660), &xs, AHORA));
    assert!(!puede_reservar(&nueva(1, 600, 720), &xs, AHORA));
    assert!(!puede_reservar(&nueva(1, 540, 780), &xs, AHORA));
}

#[test]
fn d1_conflicto_con_la_ultima_de_la_lista() {
    let xs = vec![r(1, 1, 2, 100, 200, false), r(2, 1, 2, 300, 400, false), r(3, 1, 2, 600, 660, false)];
    assert!(!puede_reservar(&nueva(1, 650, 700), &xs, AHORA));
}

// --- D2: duración positiva ---

#[test]
fn d2_duracion_cero_se_rechaza() {
    assert!(!puede_reservar(&nueva(1, 600, 600), &vec![], AHORA));
}

#[test]
fn d2_fin_antes_del_inicio_se_rechaza() {
    assert!(!puede_reservar(&nueva(1, 660, 600), &vec![], AHORA));
}

// --- D3: solo dentro del mismo recurso ---

#[test]
fn d3_mismo_horario_en_otro_recurso_se_acepta() {
    let xs = vec![r(1, 2, 2, 600, 660, false)];
    assert!(puede_reservar(&nueva(1, 600, 660), &xs, AHORA));
}

// --- D6: máximo 240 minutos, inclusive ---

#[test]
fn d6_240_minutos_se_acepta() {
    assert!(puede_reservar(&nueva(1, 600, 840), &vec![], AHORA));
}

#[test]
fn d6_241_minutos_se_rechaza() {
    assert!(!puede_reservar(&nueva(1, 600, 841), &vec![], AHORA));
}

#[test]
fn d6_valores_extremos_no_desbordan() {
    assert!(!puede_reservar(&nueva(1, 0, u64::MAX), &vec![], AHORA));
    assert!(puede_reservar(&nueva(1, u64::MAX - 240, u64::MAX), &vec![], AHORA));
}

// --- D9: nada en el pasado; empezar justo ahora se acepta ---

#[test]
fn d9_inicio_en_el_pasado_se_rechaza() {
    assert!(!puede_reservar(&nueva(1, 599, 660), &vec![], 600));
}

#[test]
fn d9_inicio_igual_a_ahora_se_acepta() {
    assert!(puede_reservar(&nueva(1, 600, 660), &vec![], 600));
}

// --- D10: la regla no depende del rol (puede_reservar no recibe rol) ---

#[test]
fn d10_no_hay_excepcion_aunque_la_reserva_existente_sea_de_otro() {
    let xs = vec![r(1, 1, 99, 600, 660, false)];
    assert!(!puede_reservar(&nueva(1, 600, 660), &xs, AHORA));
}

// --- D12: canceladas no bloquean ---

#[test]
fn d12_reserva_cancelada_no_bloquea() {
    let xs = vec![r(1, 1, 2, 600, 660, true)];
    assert!(puede_reservar(&nueva(1, 600, 660), &xs, AHORA));
}

#[test]
fn d12_cancelada_y_activa_en_el_mismo_horario_bloquea() {
    let xs = vec![r(1, 1, 2, 600, 660, true), r(2, 1, 3, 600, 660, false)];
    assert!(!puede_reservar(&nueva(1, 600, 660), &xs, AHORA));
}

// --- D5: dueño o administrador ---

#[test]
fn d5_el_dueno_puede_cancelar() {
    assert!(puede_cancelar(&Rol::Estudiante, 7, &r(1, 1, 7, 600, 660, false)));
}

#[test]
fn d5_el_admin_puede_cancelar_la_de_otro() {
    assert!(puede_cancelar(&Rol::Admin, 1, &r(1, 1, 7, 600, 660, false)));
}

#[test]
fn d5_un_tercero_no_puede_cancelar() {
    assert!(!puede_cancelar(&Rol::Estudiante, 8, &r(1, 1, 7, 600, 660, false)));
}

// --- D13: no se cancela dos veces ---

#[test]
fn d13_ya_cancelada_no_se_cancela_ni_por_el_dueno_ni_por_el_admin() {
    let c = r(1, 1, 7, 600, 660, true);
    assert!(!puede_cancelar(&Rol::Estudiante, 7, &c));
    assert!(!puede_cancelar(&Rol::Admin, 1, &c));
}

// --- D15: cancelar no usa el reloj ---

#[test]
fn d15_se_puede_cancelar_una_reserva_ya_terminada() {
    assert!(puede_cancelar(&Rol::Estudiante, 7, &r(1, 1, 7, 0, 60, false)));
}

// --- D18: un tercero no está autorizado aunque la reserva ya esté cancelada (403, no 409) ---

#[test]
fn d18_tercero_sobre_cancelada_no_esta_autorizado() {
    let c = r(1, 1, 7, 600, 660, true);
    assert!(!esta_autorizado(&Rol::Estudiante, 8, &c));
    assert!(esta_autorizado(&Rol::Estudiante, 7, &c)); // el dueño sí: su caso es 409
}
