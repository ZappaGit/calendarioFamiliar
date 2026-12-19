# ADR-001 — Rol del servicio frente a un asistente de IA externo (B2A)

- **Estado:** Propuesto
- **Fecha:** 2026-12-17
- **Ámbito:** cómo se integra este servicio con un asistente de IA que consulta datos por contrato HTTP.
- **Escrito para:** quien implemente el servicio.

## Contexto

Un asistente de IA consulta datos de un **laboratorio cliente** por contrato HTTP. Cada petición trae un manifiesto de herramientas (solo `GET`) y un token delegado de lectura (`scope=read`, 5 minutos). El asistente **no tiene datos propios** y **no decide permisos**: la autorización la hace el laboratorio en cada llamada.

Este proyecto quiere exponer a un agente de negocio (B2A, *business to agents*) el calendario de una familia: semanas lectivas, no lectivas y sin cobertura, y ofertas cercanas. Antes de escribir código hay que decidir **quién es el laboratorio** para el asistente, porque de eso depende:

- quién firma el token HS256 y con qué secreto;
- quién construye el manifiesto en cada petición;
- qué es el `ambito` del token (la familia, el centro, la vivienda);
- dónde se audita el canal del asistente;
- a qué URL base apunta el asistente (la URL sale de la configuración, nunca del manifiesto).

## Opciones

### Option A — Proyecto propio con su BFF (recomendada)

calendarioFamiliar es un laboratorio más del asistente. Tiene su **BFF** (la API Rust), su clave de servicio, su secreto HS256 y su manifiesto. El asistente lo trata como un proyecto con `url_base` propia.

- **Ventajas:**
  - Mismo patrón que cualquier otro laboratorio cliente: cero cambios en el asistente.
  - Se puede desplegar y apagar sin tocar otros servicios.
  - El `ambito` es la familia; el aislamiento entre familias queda en un solo sitio, el BFF.
- **Inconvenientes:**
  - Hay que mantener un segundo servicio y su despliegue.
  - Si más adelante el calendario se integra en otra plataforma, habrá que migrar.
- **Complejidad / coste / operación:** media / bajo (un contenedor pequeño) / un servicio más.
- **Cuándo usarla:** proyecto personal independiente, con su propio despliegue. **Es el caso actual.**

### Descartadas

- **Option B — Módulo dentro de una plataforma existente:** mezcla el dominio personal con el de otros productos.
  Se reconsidera solo si el calendario pasa a ser funcionalidad de los centros.
- **Option C — Servicio aparte detrás de un proxy en la plataforma:** dos fronteras de autorización con riesgo de
  discrepancia y sin ventaja clara para un proyecto personal.

## Decisión propuesta

**Option A.** calendarioFamiliar es un laboratorio cliente más del asistente, sin excepciones al contrato.

Reglas que se derivan:

1. El BFF construye el manifiesto con solo las herramientas de la familia autenticada.
2. El token delegado lo firma calendarioFamiliar (HS256, secreto propio). El asistente no lo verifica.
3. `ambito` = identificador opaco de la familia. Nunca un nombre ni un dato personal.
4. Las herramientas son GET de solo lectura. Las acciones salen como **borradores**; en el primer corte no hay borradores.
5. El canal del asistente se registra en la auditoría del propio servicio.

## Consecuencias

- Pruebas de frontera (fase F4 del plan): firma, `exp`, `aud`, `act`, `scope`, `ambito`, método distinto de GET.
- Pruebas negativas entre familias: un token de una familia nunca lee datos de otra.
- Sin datos reales de menores. Solo datos sintéticos en pruebas y demos.
- Pendiente: la fuente del calendario escolar y su licencia (ver ADR-003).

## Preguntas abiertas

- ¿Qué agente consume el calendario primero? Hipótesis: un agente que responde «¿qué semanas tengo sin cubrir?».
