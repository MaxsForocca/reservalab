# ReservaLab — demostración de Proof-Driven Development (PDD)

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

## Datos de demostración

Se generan con `cargo run -p reservalab-server --bin seed` (decisión D7, pendiente de aprobación).
Las credenciales de demostración se documentarán aquí cuando exista el seed.
