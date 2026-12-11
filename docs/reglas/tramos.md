# Tramos de un periodo

Un tramo es un pedazo del periodo en el que nada cambia: el mismo salario y los mismos valores legales. `Contrato::tramos` parte el periodo en cada fecha en que:

- hay un otrosí;
- cambia un valor legal (salario mínimo, auxilio, jornada, recargo dominical, inicio de la noche);
- empieza o termina el contrato;
- el empleador empieza o deja de dar el transporte (ver [auxilio de transporte](auxilio-transporte.md)).

Cada tramo trae sus días comerciales, su salario, los valores legales con su norma, los domingos y festivos, si el empleador da el transporte, y por qué empieza.

## Por qué

La ley paga cada día con lo que regía ese día. Si el salario cambia en la mitad de la quincena, cada parte se paga con el suyo.

**Ejemplo.** Salario de $2.000.000 hasta el 9 de septiembre y de $2.400.000 desde el 10. Con tramos, el sueldo de la quincena es 9 días × $66.666,67 + 6 días × $80.000 = **$1.080.000**.

## La primera quincena de julio de 2026

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/tramos-julio-2026-oscuro.svg">
  <img src="../diagramas/tramos-julio-2026.svg" alt="Primera quincena de julio de 2026: el otrosí del 10 y la jornada de 42 horas del 15 parten la quincena en tres tramos.">
</picture>

Cada vez que cambia algo arriba, empieza un tramo abajo.

Contrato con $2.000.000 y un otrosí a $2.400.000 desde el 10 de julio:

| Días | Salario | Divisor de la hora | Dominical | Noche desde | Por qué empieza |
|---|---|---|---|---|---|
| 1 al 9 | $2.000.000 | 220 (44 h) | 90 % | 19:00 | Inicio del periodo; el recargo dominical sube al 90 % |
| 10 al 14 | $2.400.000 | 220 (44 h) | 90 % | 19:00 | Otrosí |
| 15 | $2.400.000 | 210 (42 h) | 90 % | 19:00 | Jornada de 42 h (Ley 2101 de 2021) |

## Validaciones

- Si el salario de un tramo queda por debajo del mínimo vigente, error con la norma (CST arts. 145 y 147). Pasa cada enero con un salario fijo igual al mínimo del año anterior: hay que registrar el otrosí o pactar el salario mínimo, que sube solo.
- Si es integral y queda por debajo de 13 salarios mínimos, error (CST art. 132).
- El día 1 modela jornada completa. El tiempo parcial llega después.

Pruebas en `tests/casos/tramos.rs`.
