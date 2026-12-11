# Calendario comercial

La nómina colombiana cuenta los días con meses de 30 y años de 360. La librería tiene una sola función para eso, `calendario::dias`, para que nunca haya dos maneras de contar el mismo periodo.

## La regla

| Día | Cuánto pesa |
|---|---|
| Del 1 al 30 | 1 |
| El 31 | 0: no suma ni descuenta |
| El 28 de febrero (año común) | 3 |
| El 29 de febrero (año bisiesto) | 2 |

Lo que empieza un 31 cuenta desde el día siguiente. Si un plazo termina en la casilla 30 de un mes de 31 días, termina el 30.

## De dónde sale

- **Año de 360 días.** El Código Sustantivo del Trabajo proporciona las prestaciones sobre el año: cesantías de «un mes de salario por cada año de servicios y proporcionalmente por fracción de año» (art. 249) y prima de 30 días de salario por año (art. 306). La liquidación se hace con años de 360 días, que es lo mismo que 12 meses de 30.
- **Mes de 30 días.** El salario mensual se proporciona por días sobre 30. Es la convención de la nómina colombiana, no una norma con número; por eso está aquí escrita y probada.
- **El 31 trabajado.** El 31 no suma días de salario, pero si se trabaja de noche o en festivo su recargo sí se paga. Eso llega con los recargos.
- **El 31 en una incapacidad.** El certificado de incapacidad cuenta días calendario, así que el 31 puede ser un día incapacitado. Cómo se paga se decide con las ausencias.

## Ejemplos

Cada uno es una prueba en `tests/casos/calendario.rs`.

| Rango | Días |
|---|---|
| 31 de octubre a 5 de noviembre | 5 |
| 31 de octubre a 31 de octubre | 0 |
| 16 a 28 de febrero de 2026 | 15 |
| 20 a 28 de febrero de 2026 (licencia no remunerada) | 11 |
| 1 de marzo a 9 de septiembre | 189 |
| 1 de enero a 31 de diciembre | 360 |

| Plazo | Termina |
|---|---|
| 1 de julio + 90 días | 30 de septiembre |
| 1 de marzo + 90 días | 30 de mayo |
| 31 de mayo + 90 días | 30 de agosto |
| 1 de diciembre de 2026 + 90 días | 28 de febrero de 2027 |
