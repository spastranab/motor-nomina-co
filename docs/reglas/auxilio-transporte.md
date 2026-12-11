# Auxilio de transporte

El auxilio de transporte es un pago mensual del empleador para cubrir parte del costo de ir al trabajo y volver. `Contrato::devengos` lo calcula tramo por tramo, junto al [sueldo](sueldo.md): una línea por tramo con derecho, y para cada tramo sin derecho, el motivo y la norma.

## Las reglas

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/sueldo-y-auxilio-oscuro.svg">
  <img src="../diagramas/sueldo-y-auxilio.svg" alt="Sueldo y auxilio de transporte de cada tramo: el sueldo siempre; el auxilio solo sin salario integral, con salario de hasta 2 mínimos y sin transporte del empleador.">
</picture>

| Regla | Ejemplo con valores de 2026 | Norma |
|---|---|---|
| **Quién tiene derecho: tope de 2 salarios mínimos.** Se paga si el salario mensual es de hasta 2 mínimos, incluido el valor exacto. | Con $3.501.810 hay auxilio; con $3.501.811, no. | Decreto 1470 de 2025, art. 1: «devengan hasta dos (2) veces el Salario Mínimo Legal Mensual Vigente» |
| **Valor del auxilio de transporte en 2026.** $249.095 al mes. Cada tramo lleva $249.095 ÷ 30 × sus días comerciales. | Una quincena completa: $124.547,50. | Decreto 1470 de 2025, art. 1 |
| **Solo por días trabajados.** Los días que la persona no trabaja no llevan auxilio. | Retiro el 20 de mayo: del 16 al 20 son 5 días, $41.515,83. | Ley 15 de 1959, art. 2, parágrafo |
| **Con salario integral no hay auxilio de transporte.** El salario integral ya compensa los subsidios. | 13 salarios mínimos: sin auxilio. | CST art. 132, numeral 2 |
| **Si el empleador da el transporte, no hay auxilio de transporte.** Mientras la empresa lleve a la persona gratis al trabajo, no se paga el auxilio. | Transporte de la empresa desde el 1 de agosto: sin auxilio desde ese día. | Ley 15 de 1959, art. 4 |

El valor de cada año está en `parametros/legales.csv` con su decreto (ver [valores legales](valores-legales.md)). El tope se compara con el salario mínimo del mismo tramo, así que sube cada enero con el mínimo nuevo: $3.000.000 pasaba de 2 mínimos en 2025 ($2.847.000), pero no en 2026.

## Si un otrosí pasa el tope a mitad del periodo

Cada tramo se revisa con su propio salario. Con $3.400.000 hasta el 9 de agosto de 2026 y $3.600.000 desde el 10:

| Tramo | Días | Salario | Auxilio |
|---|---|---|---|
| 1 al 9 | 9 | $3.400.000 | $74.728,50 |
| 10 al 15 | 6 | $3.600.000 | Sin auxilio: pasa de 2 salarios mínimos |

## Cuando el empleador da el transporte

Se registra en la historia del contrato con su fecha, porque puede empezar y terminar en cualquier momento:

```rust
contrato.registrar(Evento::TransporteDelEmpleador { desde: fecha(2026, 8, 1) })?;
contrato.registrar(Evento::FinTransporteDelEmpleador { desde: fecha(2026, 9, 11) })?;
```

Cada fecha parte el periodo en [tramos](tramos.md). En la primera quincena de septiembre de 2026, con salario de $2.000.000, del 1 al 10 no hay auxilio y del 11 al 15 sí: 5 días, $41.515,83. El transporte empieza y termina por turnos: no se puede terminar uno que no ha empezado ni empezar otro sin terminar el anterior.

## Ejemplo: primera quincena de julio de 2026

Salario de $2.000.000, otrosí a $2.400.000 desde el 10 y jornada de 42 horas desde el 15. Los dos salarios están bajo el tope, así que los tres tramos llevan auxilio:

| Tramo | Días | Auxilio |
|---|---|---|
| 1 al 9 | 9 | $74.728,50 |
| 10 al 14 | 5 | $41.515,83 |
| 15 | 1 | $8.303,17 |
| **Quincena** | **15** | **$124.547,50** |

Con `Redondeo::AlPeso` cada línea va al peso más cercano: $74.729 + $41.516 + $8.303 = $124.548. El redondeo lo elige quien usa la librería (ver [sueldo](sueldo.md#redondeo)).

## Lo que todavía no está

- **Ausencias.** Por ahora todos los días del tramo cuentan como trabajados. Las incapacidades, licencias y vacaciones restarán días con las ausencias.
- **Salario variable.** Con comisiones u horas extra, el tope se mide distinto; llega con el salario variable.
- **Trabajo desde la casa.** Quien trabaja a distancia recibe auxilio de conectividad en lugar del de transporte.
- **Lugares sin servicio público de transporte.** El decreto paga el auxilio donde se preste ese servicio; la librería supone que se presta.
- **Aportes y prestaciones.** El auxilio no es salario para los aportes (Ley 15 de 1959, art. 2, parágrafo), pero se suma al salario para la prima y las cesantías (Ley 1 de 1963, art. 7). Eso se aplica cuando lleguen los aportes y las prestaciones.

Pruebas en `tests/casos/auxilio.rs`.
