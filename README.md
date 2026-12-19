# calendarioFamiliar

Calendario de conciliación para familias de Madrid: une el calendario escolar, los días no lectivos y la oferta de campamentos y extraescolares cercana para que una familia vea qué semanas no tiene cubiertas y qué opciones tiene.

## Estado

Fase 1 completada: dominio de días, semanas y cobertura (`crates/calendario`), con `make verify` en verde. Pendientes: importación de datos, API HTTP, frontera de acceso y despliegue. Las decisiones están en [docs/adr/](docs/adr/).

## Alcance inicial (MVP)

- Municipio: Madrid capital.
- Datos: calendario escolar de la Comunidad de Madrid (lectivos, festivos, vacaciones), importado a mano con fuente y fecha de descarga ([ADR-003](docs/adr/ADR-003-fuente-calendario-escolar.md)).
- Oferta de campamentos y extraescolares: dato manual o importado.
- Salida: JSON por familia con semanas sin cobertura y alternativas cercanas.
- Cobertura: solo los días no lectivos (festivos no lectivos y vacaciones) necesitan oferta. Un día lectivo no requiere campamento ni extraescolar.

## Arquitectura

El servicio expone sus datos a un asistente de IA externo mediante un contrato HTTP de solo lectura ([ADR-001](docs/adr/ADR-001-rol-frente-a-asistente.md)). Este proyecto expone sus datos como herramientas `GET` con token delegado propio, firmado por el propio servicio. Las escrituras no existen en el MVP.

Stack en Rust ([ADR-002](docs/adr/ADR-002-stack-rust.md)):

```mermaid
flowchart LR
    I["Asistente de IA (externo)"] -- "manifiesto + token delegado (GET)" --> API["api: axum"]
    API --> DOM["calendario: dominio puro"]
    API --> DB[("SQLite con sqlx")]
    IMP["importacion: fuentes con fecha y origen"] --> DB
```

| Crate | Responsabilidad |
|---|---|
| `calendario` | Dominio puro: días, semanas y cobertura. Sin E/S, sin axum ni sqlx. |
| `importacion` | Lectura de fuentes con fuente, fecha de descarga y licencia. |
| `api` | HTTP con axum: rutas de lectura, manifiesto y frontera de acceso. |
| `token-delegado` | Verificación del token delegado (HS256). |

Calidad: `make verify` ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test`, y debe acabar en `VERIFY OK`.

## Principios

- Datos de familias: mínimos, cifrados en reposo cuando se guarden, y tratados como datos personales desde el primer día.
- Sin datos reales de menores en el repositorio: solo datos sintéticos en pruebas y demos.
- Cada dato importado guarda fuente y fecha de descarga.
- El dominio no depende de nada externo.

## Pendiente de decidir

- Fuente exacta del calendario escolar y su licencia ([ADR-003](docs/adr/ADR-003-fuente-calendario-escolar.md)).
- Si la oferta de campamentos tiene fuente abierta o se mantiene a mano.

## Licencia

MIT. Ver [LICENSE](LICENSE).
