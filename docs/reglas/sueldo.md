# Sueldo de cada tramo

El sueldo de un periodo se calcula tramo por tramo: cada tramo se paga con el salario que regía esos días. `Contrato::devengos` devuelve una línea de sueldo por tramo, con sus días, el salario mensual, el valor y la norma.

## La regla

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/sueldo-y-auxilio-oscuro.svg">
  <img src="../diagramas/sueldo-y-auxilio.svg" alt="Sueldo y auxilio de transporte de cada tramo: el sueldo siempre; el auxilio solo sin salario integral, con salario de hasta 2 mínimos y sin transporte del empleador.">
</picture>

**Sueldo del tramo = salario mensual ÷ 30 × días comerciales del tramo.**

Los días comerciales salen del [calendario](calendario.md): meses de 30 días, el 31 pesa 0 y febrero se completa a 30. Por eso una quincena completa siempre vale 15 días, tenga el mes 28, 30 o 31.

| Periodo | Días del calendario | Días comerciales | Sueldo con $1.750.905 |
|---|---|---|---|
| 1 al 15 de enero de 2026 | 15 | 15 | $875.452,50 |
| 16 al 31 de enero de 2026 | 16 | 15 | $875.452,50 |
| 16 al 28 de febrero de 2026 | 13 | 15 | $875.452,50 |
| Marzo de 2026 completo | 31 | 30 | $1.750.905 |

## De dónde sale

- **Mes de 30 días.** El salario mensual se divide por 30 para hallar el valor del día. Es la convención de la nómina colombiana, escrita en la regla del [calendario](calendario.md). La planilla de aportes la exige: los días cotizados «deben corresponder a 30 días indistintamente de si el mes tiene 28, 30 o 31 días» (Resolución 2388 de 2016, anexo técnico 2, numeral 2.1.2.3.11).
- **Cada día con su salario.** Si un otrosí cambia el salario a mitad del periodo, el periodo se parte en [tramos](tramos.md) y cada parte se paga con el suyo.

## Ejemplo: primera quincena de julio de 2026

Salario de $2.000.000 y un otrosí a $2.400.000 desde el 10 de julio. La jornada baja a 42 horas el 15, así que hay tres tramos:

| Tramo | Días | Salario mensual | Sueldo |
|---|---|---|---|
| 1 al 9 | 9 | $2.000.000 | $600.000 |
| 10 al 14 | 5 | $2.400.000 | $400.000 |
| 15 | 1 | $2.400.000 | $80.000 |
| **Quincena** | **15** | | **$1.080.000** |

```rust
use motor_nomina_co::prelude::*;

let mut contrato = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90))
    .con_salario(pesos(2_000_000));
contrato.registrar(Evento::Otrosi { desde: fecha(2026, 7, 10), salario: pesos(2_400_000) })?;

let devengos = contrato.devengos(Quincena::primera(2026, 7), Vigencias::oficiales(), Redondeo::SinRedondeo)?;
assert_eq!(devengos.lineas.len(), 3);
assert_eq!(devengos.total(Concepto::Sueldo), pesos(1_080_000));
```

## Redondeo

La ley no fija cómo redondear el sueldo, así que lo elige quien usa la librería y no hay un valor por defecto:

- `Redondeo::SinRedondeo` guarda cada línea exacta, hasta el centavo: $2.000.000 ÷ 30 × 5 = $333.333,33.
- `Redondeo::AlPeso` lleva cada línea al peso más cercano: $333.333.

Una división entre 30 puede dejar fracciones de centavo; en ese caso «sin redondeo» guarda hasta el centavo, con la mitad hacia arriba. El redondeo que sí fija la ley es el de los aportes (Decreto 780 de 2016, art. 3.2.1.5, modificado por el Decreto 1990 de 2016), y llega con ellos.

## Casos especiales

- **Retiro a mitad de periodo.** Se paga hasta el último día del contrato. Renuncia con último día el 20 de mayo: del 16 al 20 son 5 días.
- **Ingreso el 31.** El 31 pesa 0: ese mes no suma días de sueldo. La línea aparece con 0 días y $0.
- **Salario mínimo pactado.** Sube solo el 1 de enero: la segunda quincena de diciembre de 2025 se paga con $1.423.500 y la primera de enero de 2026 con $1.750.905.
- **Salario integral.** Se paga por días igual que cualquier salario.
- **Año sin decreto.** Si falta el salario mínimo del año, la respuesta es el error `FaltaDecreto`, como en los tramos.
- **Ausencias.** Por ahora todos los días del tramo cuentan como trabajados. Incapacidades, licencias y vacaciones llegan con las ausencias.

Pruebas en `tests/casos/sueldo.rs`.
