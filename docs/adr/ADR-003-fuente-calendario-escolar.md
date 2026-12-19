# ADR-003 — Fuente del calendario escolar y de la oferta

- **Estado:** Propuesto (la fuente exacta sigue sin verificar)
- **Fecha:** 2026-12-17

## Contexto

El README del proyecto deja pendiente «la fuente exacta del calendario escolar y su licencia». Sin ella, la fase F2
(importación) no puede empezar con datos reales. Todas las pruebas usan **datos sintéticos** en cualquier caso.

## Opciones

### Option A — Fichero del calendario oficial, importado a mano en un CSV/JSON versionado (recomendada para el MVP)

- Se descarga el calendario publicado por la Comunidad de Madrid, se revisa y se guarda como fichero con
  `fuente` (URL), `fecha_descarga` y `licencia` en la cabecera.
- **Ventajas:** sin dependencia de un formato web que cambie; control total; fácil de probar.
- **Inconvenientes:** hay que repetirlo cada curso.
- **Cuándo:** MVP, un único municipio, pocas actualizaciones al año.

### Descartadas o diferidas

- **Option B — Importador automático desde la web oficial (diferida):** el formato de la web puede cambiar sin aviso y
  la licencia no está verificada. Se reconsidera cuando la fuente esté verificada.
- **Option C — Datos introducidos por la familia (solo complemento):** no sustituye al calendario escolar, que es el
  valor principal del proyecto.

## Decisión propuesta

**Option A** para el MVP, con cada dato importado con `fuente` y `fecha_descarga` (requisito de README). La
**licencia se verifica antes de usar datos reales**; hasta entonces, solo datos sintéticos. Option B queda para después.

## Preguntas abiertas

- URL exacta del calendario escolar de la Comunidad de Madrid y su licencia de uso. **Sin verificar.**
- Si existe fuente abierta para la oferta de campamentos y extraescolares, o se mantiene a mano (README, pendiente).
