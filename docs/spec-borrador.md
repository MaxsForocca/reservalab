# Borrador de especificación (NO aprobado)

Punto de partida redactado durante la investigación. `/pdd-plan` lo usa como insumo para generar
`verified/src/spec.rs` y `docs/spec.md`; no se copia sin revisar.

Estado conocido del borrador:

- La parte ejecutable de `puede_reservar` **compila con cargo normal** y pasa pruebas unitarias básicas
  (probado con `vstd = "=0.0.0-2026-11-29-0413"`).
- **No se ha corrido Verus** sobre él todavía: `/pdd-setup` lo prueba como experimento en un directorio temporal.
- `puede_cancelar` usa igualdad de enums en `ensures`; puede requerir `derive(PartialEq)` o un `spec fn es_admin`.

```rust
use vstd::prelude::*;

verus! {

pub struct Reserva { pub recurso: u64, pub inicio: u64, pub fin: u64, pub usuario: u64 }

pub enum Rol { Estudiante, Admin }

// D1 + D3: intervalos semiabiertos del mismo recurso
pub open spec fn se_solapan(a: Reserva, b: Reserva) -> bool {
    a.recurso == b.recurso && a.inicio < b.fin && b.inicio < a.fin
}

pub open spec fn sin_conflicto(n: Reserva, xs: Seq<Reserva>) -> bool {
    forall|i: int| 0 <= i < xs.len() ==> !se_solapan(n, xs[i])
}

// D2 + D4: se acepta si y solo si es válida y no hay conflicto
pub fn puede_reservar(n: &Reserva, xs: &Vec<Reserva>) -> (ok: bool)
    ensures ok <==> (n.inicio < n.fin && sin_conflicto(*n, xs@)),
{
    if n.inicio >= n.fin { return false; }
    let mut i: usize = 0;
    while i < xs.len()
        invariant
            0 <= i <= xs.len(),
            n.inicio < n.fin,
            forall|j: int| 0 <= j < i ==> !se_solapan(*n, xs@[j]),
        decreases xs.len() - i,
    {
        let e = &xs[i];
        if e.recurso == n.recurso && n.inicio < e.fin && e.inicio < n.fin {
            return false;
        }
        i += 1;
    }
    true
}

// D5: cancela el dueño o un administrador
pub fn puede_cancelar(rol: &Rol, usuario: u64, r: &Reserva) -> (ok: bool)
    ensures ok <==> (*rol === Rol::Admin || r.usuario == usuario),
{
    match rol { Rol::Admin => true, Rol::Estudiante => r.usuario == usuario }
}

} // verus!
```
