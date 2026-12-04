# ReservaLab — demostración de Proof-Driven Development (PDD)

[![verify](https://github.com/MaxsForocca/reservalab/actions/workflows/verify.yml/badge.svg)](https://github.com/MaxsForocca/reservalab/actions/workflows/verify.yml)

La CI (GitHub Actions) ejecuta en cada push y PR la auditoría de confianza + Verus (`./scripts/verify.sh`) y `cargo test --workspace`; falla si la prueba formal o alguna prueba empírica falla.

Sistema mínimo de reservas de laboratorios cuya regla central —dos reservas del mismo recurso nunca se
solapan, y solo el dueño o un administrador cancela— está **demostrada formalmente con Verus**.
El código lo escribe un agente (Claude Code); el equipo aprueba intención, especificación y frontera de confianza.

Basado en: [Formally verifying agent-written full-stack web apps with PDD Kit](https://www.microsoft.com/en-us/research/blog/formally-verifying-agent-written-full-stack-web-apps-with-pdd-kit/) (Microsoft Research, 2026).

## Requisitos (Linux)

```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Verus 0.2026.11.29.f823b28 (descargar el zip x86-linux de los releases de verus-lang/verus)
mkdir -p ~/verus && unzip ~/Descargas/verus-0.2026.11.29.f823b28-x86-linux.zip -d ~/verus
echo 'export PATH="$HOME/verus/verus-x86-linux:$PATH"' >> ~/.zshrc   # o ~/.bashrc
rustup install 1.100.0-x86_64-unknown-linux-gnu

verus --version && cargo verus --help
```

## Uso

```bash
./scripts/verify.sh          # auditoría de confianza + Verus
cargo test --workspace       # pruebas empíricas
./scripts/mutate.sh          # pruebas de mutación por cláusula
```

## Ciclo PDD con Claude Code

Abrir `claude` en la raíz del repositorio y ejecutar en orden:

| Comando | Etapas | Resultado |
| --- | --- | --- |
| `/pdd-setup` | 0 | Entorno comprobado |
| `/pdd-plan` | 1–5 | Intención, TCB y especificación aprobadas; plan de tareas |
| `/pdd-prove` | 6–7 | Código verificado, servidor, pruebas, mutación, PR con recibo |
| `/pdd-mutate` | 6 | Pruebas de mutación (también lo llama `/pdd-prove`) |
| `/pdd-ship` | 8 | Verificación en CI |

Evidencia de cada etapa: carpeta `docs/` (la bitácora alimenta el informe técnico).

## Datos de demostración (D7)

```bash
cargo run -p reservalab-server --bin seed     # borra y crea reservalab.db
cargo run -p reservalab-server                # http://localhost:3000
```

| Usuario | Clave | Rol |
| --- | --- | --- |
| `admin` | `admin123` | Administrador |
| `ana` | `ana123` | Estudiante |
| `luis` | `luis123` | Estudiante |

Solo para demostración local: el hash bcrypt se calcula al ejecutar el seed, nunca se guarda en el repo.

Recursos: Laboratorio de Redes (1), Laboratorio de Física (2), Sala de Proyección (3). Reservas (mañana, UTC):
ana en Redes 14:00–15:00, luis en Física 14:00–16:00, admin en Redes 16:00–17:00.
**Rechazo por solapamiento:** reservar Redes mañana 14:30–15:30 UTC → 409.

Variables: `RESERVALAB_BD` (ruta de la BD, por defecto `reservalab.db`) y `RESERVALAB_SECRETO` (firma de JWT;
sin ella se usa un secreto de desarrollo y el servidor lo avisa).

## API

| Método y ruta | Cuerpo | Respuestas |
| --- | --- | --- |
| `POST /login` | `{nombre, clave}` | 200 `{token, usuario, rol}` · 401 |
| `GET /recursos` | — | 200 · 401 |
| `GET /reservas` | — | 200 · 401 |
| `POST /reservas` | `{recurso, inicio, fin}` (minutos UTC desde epoch) | 201 `{id}` · 400 · 401 · 404 · 409 · 500 |
| `DELETE /reservas/{id}` | — | 204 · 400 · 401 · 403 · 404 · 409 · 500 |
