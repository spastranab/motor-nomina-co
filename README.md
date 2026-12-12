# motor-nomina-co

[![Pruebas](https://github.com/spastranab/motor-nomina-co/actions/workflows/pruebas.yml/badge.svg)](https://github.com/spastranab/motor-nomina-co/actions/workflows/pruebas.yml)

Librería en Rust para el cálculo de nómina colombiana. Modela el contrato laboral como una secuencia cronológica de eventos (condiciones iniciales y novedades posteriores) y determina su estado jurídico en cualquier fecha, sus prórrogas y los subperiodos de liquidación dentro de cada ciclo de pago, vinculando cada parámetro a su sustento normativo.

## Cómo funciona

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagramas/flujo-oscuro.svg">
  <img src="docs/diagramas/flujo.svg" alt="Cómo funciona: los hechos con fecha forman la historia del contrato; de ella salen el estado en cada fecha, los tramos de cada periodo y el sueldo y el auxilio de transporte de cada tramo.">
</picture>

La aplicación cliente aporta los eventos contractuales fechados; a partir de ellos, el motor deriva el estado vigente y la partición en tramos de liquidación. Los nodos en línea punteada corresponden a los módulos de cálculo en desarrollo (recargos, ausencias, aportes, prestaciones y liquidación final).

## Qué hace hoy

| Módulo | Alcance funcional | Especificación |
|---|---|---|
| Calendario comercial | Cómputo bajo convención 30/360; tratamiento del día 31 y cierre de febrero | [calendario](docs/reglas/calendario.md) |
| Festivos | Determinación de los 18 festivos anuales de Colombia, aplicando traslado al lunes (Ley 51 de 1983) | [festivos](docs/reglas/festivos.md) |
| Valores legales por fecha | Salario mínimo, auxilio de transporte, jornada máxima, recargo dominical e inicio de jornada nocturna, indexados por vigencia y norma | [valores legales](docs/reglas/valores-legales.md) |
| Historia contractual | Contratos a término indefinido, término fijo (prórroga automática y límite de 4 años según Ley 2466 de 2025) y obra o labor; otrosíes, notificaciones de no renovación con alerta desde 45 días antes del vencimiento, terminación y anulación | [término fijo](docs/reglas/termino-fijo.md), [obra o labor](docs/reglas/obra-o-labor.md) |
| Tramos de liquidación | Partición de un periodo de pago ante variaciones salariales o cambios de vigencia normativa | [tramos](docs/reglas/tramos.md) |
| Sueldo y auxilio de transporte | Sueldo de cada tramo (salario ÷ 30 × días comerciales) y auxilio de transporte proporcional a sus días, con tope de 2 salarios mínimos y sin auxilio con salario integral o transporte del empleador; redondeo al centavo o al peso, a elección de quien usa la librería | [sueldo](docs/reglas/sueldo.md), [auxilio de transporte](docs/reglas/auxilio-transporte.md) |

Hoja de ruta de los siguientes módulos, en orden de implementación: recargos y horas extra, ausentismo, bases de cotización y aportes, prestaciones sociales, liquidación definitiva y retención en la fuente.

## Instalación

```toml
[dependencies]
motor-nomina-co = { git = "https://github.com/spastranab/motor-nomina-co" }
```

## Guía paso a paso

Cada sección es un módulo del motor, en el orden en que trabaja: su diagrama, un ejemplo corto y lo que imprime. Todas usan el mismo contrato, un término fijo de 90 días con un otrosí, y cada ejemplo se corre por separado con `cargo run --example <nombre>`.

### 1. El contrato y su estado

El contrato es una historia de hechos con fecha: lo pactado, los otrosíes, las notificaciones y la terminación. De esa historia sale su estado en cualquier fecha: si sigue vigente, si se renovó por ley, hasta cuándo se puede notificar la no renovación y hasta dónde llega el tope de 4 años.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagramas/termino-fijo-oscuro.svg">
  <img src="docs/diagramas/termino-fijo.svg" alt="Término fijo: en cada vencimiento sin notificación a tiempo el contrato se renueva, hasta el tope de 4 años; si la persona sigue después del tope, es indefinido desde el inicio.">
</picture>

```rust
use motor_nomina_co::prelude::*;

// Término fijo de 90 días con un otrosí.
let mut contrato = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90))
    .con_salario(pesos(2_000_000));
contrato.registrar(Evento::Otrosi { desde: fecha(2026, 7, 10), salario: pesos(2_400_000) })?;

// ¿Cómo está el contrato hoy?
println!("{}", contrato.estado_al(fecha(2026, 7, 20)));
```

```text
Estado al 20-jul-2026: vigente, término fijo.
En su prórroga 1. Termina el 30-ago-2026.
Renovación: por decidir. La notificación de no renovación va a más tardar el 31-jul-2026 (faltan 11 días).
Puede durar hasta el 28-feb-2030 (tope de 4 años).
- prórroga 1: vencía el 30-may-2026 y ninguna parte notificó a más tardar el 30-abr-2026 que quería terminarlo, así que se renovó por un término igual hasta el 30-ago-2026 (CST art. 46, modificado por la Ley 2466 de 2025 art. 6)
! vence el 30-ago-2026: para no renovarlo hay que notificar a más tardar el 31-jul-2026 (faltan 11 días); si nadie notifica, se renueva por un término igual hasta el 30-nov-2026 (CST art. 46, modificado por la Ley 2466 de 2025 art. 6)
```

| Ejemplos de esta parte | Qué muestra |
|---|---|
| [`examples/estado_del_contrato.rs`](examples/estado_del_contrato.rs) | El estado de un término fijo con un otrosí en una fecha |
| [`examples/vencimientos.rs`](examples/vencimientos.rs) | Varios contratos en una fecha: cuáles hay que decidir y hasta cuándo se puede notificar |
| [`examples/terminaciones.rs`](examples/terminaciones.rs) | Un término fijo que no se renueva y una renuncia a mitad de quincena |

Reglas: [término fijo](docs/reglas/termino-fijo.md), [obra o labor](docs/reglas/obra-o-labor.md).

### 2. Los tramos de la quincena

Un periodo de pago se parte en tramos cada vez que cambia algo: el salario por un otrosí, o un valor legal por una norma nueva. Cada tramo lleva sus días comerciales y los valores que rigen esos días.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagramas/tramos-julio-2026-oscuro.svg">
  <img src="docs/diagramas/tramos-julio-2026.svg" alt="Primera quincena de julio de 2026: el otrosí del 10 y la jornada de 42 horas del 15 parten la quincena en tres tramos.">
</picture>

```rust
// ¿Qué cambia dentro de esta quincena?
let tramos = contrato.tramos(Quincena::primera(2026, 7), Vigencias::oficiales())?;
```

```text
Quincena del 1-jul-2026 al 15-jul-2026:
- del 1-jul-2026 al 9-jul-2026 (9 días): salario $2.000.000, hora ÷ 220 (44 h), dominical 90 %, noche desde 19:00
    por qué empieza: inicio del periodo
    por qué empieza: recargo dominical y festivo: 90 % (Ley 2466 de 2025 art. 14: CST art. 179 parágrafo transitorio)
    domingo 5-jul-2026
- del 10-jul-2026 al 14-jul-2026 (5 días): salario $2.400.000, hora ÷ 220 (44 h), dominical 90 %, noche desde 19:00
    por qué empieza: otrosí: salario $2.400.000
    domingo 12-jul-2026
- del 15-jul-2026 al 15-jul-2026 (1 día): salario $2.400.000, hora ÷ 210 (42 h), dominical 90 %, noche desde 19:00
    por qué empieza: jornada máxima semanal: 42 h (Ley 2101 de 2021 art. 3; CST art. 161 modificado por la Ley 2466 de 2025 art. 11)
```

Ejemplo: [`examples/tramos_de_la_quincena.rs`](examples/tramos_de_la_quincena.rs). Reglas: [tramos](docs/reglas/tramos.md), [calendario](docs/reglas/calendario.md), [festivos](docs/reglas/festivos.md), [valores legales](docs/reglas/valores-legales.md).

### 3. Sueldo y auxilio de transporte

Cada tramo se paga con su salario: salario ÷ 30 × días comerciales. El auxilio de transporte se suma por los mismos días cuando el salario no pasa de 2 mínimos, no es integral y el empleador no da el transporte. El redondeo lo elige quien usa la librería: al centavo o al peso.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagramas/sueldo-y-auxilio-oscuro.svg">
  <img src="docs/diagramas/sueldo-y-auxilio.svg" alt="Sueldo y auxilio de transporte de cada tramo: el sueldo siempre; el auxilio solo sin salario integral, con salario de hasta 2 mínimos y sin transporte del empleador.">
</picture>

```rust
// ¿Cuánto se gana en la quincena?
let devengos = contrato.devengos(Quincena::primera(2026, 7), Vigencias::oficiales(), Redondeo::SinRedondeo)?;
```

```text
- sueldo del 1-jul-2026 al 9-jul-2026: $2.000.000 ÷ 30 × 9 = $600.000 (mes de 30 días; Resolución 2388 de 2016 (PILA))
- auxilio de transporte del 1-jul-2026 al 9-jul-2026: $249.095 ÷ 30 × 9 = $74.728,50 (Decreto 1470 de 2025; solo días trabajados: Ley 15 de 1959, art. 2, parágrafo)
- sueldo del 10-jul-2026 al 14-jul-2026: $2.400.000 ÷ 30 × 5 = $400.000 (mes de 30 días; Resolución 2388 de 2016 (PILA))
- auxilio de transporte del 10-jul-2026 al 14-jul-2026: $249.095 ÷ 30 × 5 = $41.515,83 (Decreto 1470 de 2025; solo días trabajados: Ley 15 de 1959, art. 2, parágrafo)
- sueldo del 15-jul-2026 al 15-jul-2026: $2.400.000 ÷ 30 × 1 = $80.000 (mes de 30 días; Resolución 2388 de 2016 (PILA))
- auxilio de transporte del 15-jul-2026 al 15-jul-2026: $249.095 ÷ 30 × 1 = $8.303,17 (Decreto 1470 de 2025; solo días trabajados: Ley 15 de 1959, art. 2, parágrafo)
Total: sueldo $1.080.000, auxilio de transporte $124.547,50
```

Los tramos sin auxilio salen con su motivo y su norma. Por ejemplo, cuando el empleador da el transporte:

```rust
contrato.registrar(Evento::TransporteDelEmpleador { desde: fecha(2026, 8, 1) })?;
contrato.registrar(Evento::FinTransporteDelEmpleador { desde: fecha(2026, 9, 11) })?;
```

```text
Salario de $4.000.000:
- sin auxilio del 1-sep-2026 al 15-sep-2026: el salario $4.000.000 pasa de 2 salarios mínimos ($3.501.810) (Decreto 1470 de 2025: hasta 2 salarios mínimos)
Salario integral:
- sin auxilio del 1-sep-2026 al 15-sep-2026: el salario integral ya compensa los subsidios (CST art. 132, numeral 2)
Transporte del empleador:
- sin auxilio del 1-sep-2026 al 10-sep-2026: el empleador da el transporte (Ley 15 de 1959, art. 4)
- auxilio del 11-sep-2026 al 15-sep-2026: $249.095 ÷ 30 × 5 = $41.515,83
```

| Ejemplos de esta parte | Qué muestra |
|---|---|
| [`examples/sueldo_y_auxilio.rs`](examples/sueldo_y_auxilio.rs) | El sueldo y el auxilio de cada tramo de la quincena, con el total |
| [`examples/sin_auxilio.rs`](examples/sin_auxilio.rs) | Los tres casos sin auxilio: salario de más de 2 mínimos, salario integral y transporte del empleador |

Reglas: [sueldo](docs/reglas/sueldo.md), [auxilio de transporte](docs/reglas/auxilio-transporte.md).

## Cada regla con su norma

Cada módulo cuenta con su especificación en [`docs/reglas/`](docs/reglas), donde se documenta la fuente legal aplicable, la regla implementada por el motor, los criterios adoptados frente a ambigüedades interpretativas y casos de ejemplo resueltos. Cada caso respalda una prueba automatizada en [`tests/casos/`](tests/casos), construida a partir de escenarios operativos de nómina con datos ficticios.

Los parámetros legales se mantienen en [`parametros/legales.csv`](parametros/legales.csv), registrados con su fecha de entrada en vigor y su referencia normativa; el sistema rechaza cualquier entrada que carezca de sustento legal explícito.

## Licencia

Este proyecto se distribuye bajo un esquema de doble licencia:

- **Código abierto (AGPL-3.0):** Puedes usar, modificar y distribuir esta librería de forma gratuita bajo los términos de la licencia [GNU AGPLv3](LICENSE). Si integras este motor en una aplicación distribuida o en un servicio accesible a través de red (SaaS/API), debes liberar el código fuente completo de tu aplicación bajo la misma licencia.
- **Licencia comercial:** Si deseas incorporar `motor-nomina-co` dentro de software propietario o servicios cerrados sin las obligaciones de copyleft de la AGPL-3.0, puedes adquirir una [licencia comercial](COMMERCIAL.md).

## Contribuciones

Las contribuciones son bienvenidas mediante *Pull Requests*. Para poder mantener el esquema de doble licencia del proyecto, al enviar un aporte aceptas firmar nuestro acuerdo de contribución ([CLA](CLA.md)), conservando siempre los derechos de autor sobre tu código. Ver [CONTRIBUTING.md](CONTRIBUTING.md).

## Aviso

Esta librería no reemplaza la asesoría de un contador o abogado laboral. Si encuentras una regla mal aplicada, abre un *issue* con la norma que la contradice.
