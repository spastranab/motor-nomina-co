# Término fijo: renovación, notificación y tope de 4 años

El contrato guarda cómo se pactó y lo que le pasó. Su estado en una fecha (`Contrato::estado_al`) se deriva de esa historia y del art. 46 del Código Sustantivo del Trabajo, modificado por la Ley 2466 de 2025, art. 6.

## Las reglas

**Renovación automática.** La norma dice: «Si con treinta (30) días de antelación al vencimiento del plazo pactado o su prórroga, ninguna de las partes manifestare su intención de terminar el contrato, este se entenderá renovado por un término igual al inicialmente pactado o al de su prórroga». La librería:

- Cuenta los 30 días en días del calendario: para un vencimiento el 30 de mayo, la notificación debe hacerse a más tardar el 30 de abril.
- Registra la notificación como `Evento::NotificacionDeNoRenovacion`. La norma ya no exige que sea escrita, pero sí que exista.
- Si la notificación llega tarde, el contrato se renueva y queda una alerta.

**Menos de un año.** «La cuarta prórroga automática será por un período de un (1) año». Las tres primeras son iguales a lo pactado.

**Tope de 4 años.** Los contratos a término fijo se pactan «por un término no mayor a cuatro (4) años», y la renovación no puede superar ese límite. Si no se cumplen las condiciones, el contrato «se entenderá celebrado a término indefinido desde el inicio». Para los contratos que ya estaban vigentes, el límite «se contabilizará a partir de la entrada en vigencia de esta ley» (25 de junio de 2025).

**Cómo se cuenta el plazo.** Si lo pactado son meses completos (del 1 de enero al 31 de diciembre), se renueva por meses del calendario. Si se pactó en días (90 días), se renueva por días comerciales (ver [calendario](calendario.md)).

## Cuándo hay que decidir

Para cada término fijo vigente, el estado dice dónde está frente a su próximo vencimiento (`Estado::vencimiento`):

| Estado | Cuándo | Qué hacer |
|---|---|---|
| `Lejos` | Faltan más de 45 días para el vencimiento | Nada todavía |
| `PorDecidir` | Desde 45 días antes del vencimiento hasta el último día para notificar (30 días antes) | Decidir: si no se renueva, notificar; si se renueva, no hacer nada |
| `Tarde` | Pasó el último día para notificar y no hubo notificación | El contrato se renueva |
| `Notificado` | Hubo notificación a tiempo | Termina en el vencimiento: liquidar |

En `PorDecidir` el estado trae los días que faltan para el último día de notificación y una alerta con lo que pasa si nadie notifica: hasta cuándo se renueva o, si vence en el tope de 4 años, que seguir después lo vuelve indefinido.

Los 30 días son de la ley. Los 45 son una decisión de la empresa para tener 15 días de margen; se cambian con `Contrato::con_anticipacion_de_notificacion`.

| Ejemplo: vence el 30-may-2026 | Estado |
|---|---|
| 14-abr | `Lejos` |
| 15-abr | `PorDecidir`, faltan 15 días |
| 30-abr | `PorDecidir`, hoy es el último día |
| 1-may | `Tarde`: se renueva hasta el 30-ago |

## Qué pasa en cada vencimiento

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/termino-fijo-oscuro.svg">
  <img src="../diagramas/termino-fijo.svg" alt="Término fijo: en cada vencimiento sin notificación a tiempo el contrato se renueva, hasta el tope de 4 años; si la persona sigue después del tope, es indefinido desde el inicio.">
</picture>

## Lecturas de la norma

Son decisiones de la librería donde la norma no es literal. Están marcadas para revisión legal.

- Si una prórroga pasaría el tope, la librería la corta en el tope. Si la persona sigue trabajando después, el contrato pasa a indefinido desde el inicio.
- Una notificación cuenta solo para el periodo en el que se hace.
- Terminar «por vencimiento» sin notificación a tiempo deja una alerta: el contrato ya se había renovado, y terminarlo es un despido sin justa causa (arts. 46 y 64).

## Ejemplo: 90 días desde el 1 de marzo de 2026, sin notificación

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/termino-fijo-ejemplo-oscuro.svg">
  <img src="../diagramas/termino-fijo-ejemplo.svg" alt="Término fijo de 90 días desde el 1 de marzo de 2026, sin notificación: tres prórrogas iguales, tres de un año hasta el tope de 4 años y, si sigue, indefinido desde el inicio.">
</picture>

| Periodo | Hasta | Por qué |
|---|---|---|
| Pactado | 30-may-2026 | 90 días comerciales |
| Prórroga 1 | 30-ago-2026 | Nadie notificó a más tardar el 30-abr |
| Prórroga 2 | 30-nov-2026 | Igual |
| Prórroga 3 | 28-feb-2027 | Igual |
| Prórroga 4 | 29-feb-2028 | La cuarta es de un año |
| Prórrogas 5 y 6 | 28-feb-2029 y 28-feb-2030 | Iguales a la anterior |
| Tope | 28-feb-2030 | 4 años desde el inicio |
| Desde el 1-mar-2030 | Indefinido | Siguió después del tope |

Pruebas en `tests/casos/contrato.rs`.
