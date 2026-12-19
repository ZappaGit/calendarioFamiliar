# ADR-002 — Stack en Rust para el servicio

- **Estado:** Propuesto
- **Fecha:** 2026-12-17
- **Sustituye:** el stack previsto inicialmente en el README (FastAPI, arq, Redis, n8n).

## Contexto

El usuario quiere la implementación en **Rust**. El asistente con el que se integra el servicio está escrito en otro lenguaje, pero se comunican **por contrato HTTP**: no hay código compartido. Por tanto, el lenguaje de este servicio es decisión propia.

Restricciones de la plataforma:

- El servidor de despliegue tiene **1 CPU y 927 MB**, y cada servicio pequeño se limita a 128 MB.
- El servicio debe ser pequeño, con arranque rápido y sin runtime externo.
- Las pruebas no pueden depender de red ni de secretos.

## Opciones

### Option A — Postgres con sqlx (diferida)

No entra en el MVP. Se evalúa cuando haya más de un usuario. Postgres añadiría un contenedor que hay que medir frente al límite de 128 MB.

### Option B — axum + tokio + serde + sqlx (SQLite) (recomendada para el MVP)

- **Ventajas:**
  - Sin servicio de base de datos: un único fichero y un solo contenedor. Cabe en 128 MB con holgura.
  - Las pruebas usan una base en memoria: rápidas y sin red.
  - Migración futura a Postgres con el mismo `sqlx` (cambio de driver y de SQL).
- **Inconvenientes:**
  - Un solo escritor a la vez. Para un proyecto personal sobra.
  - Hay que cuidar el volumen de disco del contenedor.
- **Complejidad / coste / operación:** baja / nulo / un fichero con copia de seguridad.
- **Cuándo:** MVP y proyecto personal con pocos usuarios.

### Descartadas

- **Option C — Ficheros JSON versionados en git:** el repositorio es público y mezclaría datos reales con sintéticos.
  Solo se usa como fixture de pruebas, nunca como almacén.

## Decisión propuesta

- **Lenguaje:** Rust estable, edición 2024, con `cargo`.
- **Runtime HTTP:** `axum` sobre `tokio`. Serialización con `serde`.
- **Pruebas:** `cargo test` con pruebas unitarias en el crate de dominio y de integración contra el servicio (sin red).
  Pruebas de propiedades con `proptest` para el cálculo de semanas.
- **Persistencia:** **Option B (SQLite con `sqlx`)** para el MVP, con migraciones versionadas. La migración a Postgres
  (Option A) se decide cuando haya más de un usuario.
- **Calidad:** `cargo fmt --check`, `cargo clippy -- -D warnings` y `cargo test` en `make verify`, que debe acabar en
  `VERIFY OK`.
- **Sin dependencias de terceros en el dominio:** el crate de dominio no depende de `axum` ni de `sqlx`.

## Consecuencias

- El proyecto compila con Rust estable en el entorno de desarrollo (cargo 1.100).
- Un contenedor en Rust compilado debe caber en 128 MB. Se mide en la fase F6, no se supone.
- El contrato con el asistente se verifica con un doble simulado y una colección de pruebas HTTP, sin LLM real.

## Preguntas abiertas

- ¿Se acepta SQLite para el MVP y Postgres después (Option B frente a A)?
