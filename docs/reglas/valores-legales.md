# Valores legales por fecha

Los valores que la ley cambia con el tiempo viven en `parametros/legales.csv`, cada uno con la fecha desde la que rige y la norma que lo fija. La librería resuelve cada valor por la fecha real del día. Si un valor cambia a mitad de un periodo, el periodo se parte en tramos (ver [tramos](tramos.md)).

## Los valores del día 1

| Valor | Cambios | Norma |
|---|---|---|
| Salario mínimo | $1.160.000 (2023), $1.300.000 (2024), $1.423.500 (2025), $1.750.905 (2026) | Decretos 2613/2022, 2292/2023, 1572/2024 y 1469/2025 (mantenido por el Decreto 0159/2026) |
| Auxilio de transporte | $140.606, $162.000, $200.000, $249.095 | Decretos 2614/2022, 2293/2023, 1573/2024 y 1470/2025 |
| Jornada máxima semanal | 48 h; 47 h desde el 15-jul-2023; 46 h desde el 15-jul-2024; 44 h desde el 15-jul-2025; 42 h desde el 15-jul-2026 | Ley 2101 de 2021, art. 3 (publicada el 15-jul-2021) |
| Recargo dominical y festivo | 75 %; 80 % desde el 1-jul-2025; 90 % desde el 1-jul-2026; 100 % desde el 1-jul-2027 | CST art. 179, modificado por la Ley 2466 de 2025, art. 14 |
| Inicio del trabajo nocturno | 21:00; 19:00 desde el 25-dic-2025 | CST art. 160, modificado por la Ley 1846 de 2017 y por la Ley 2466 de 2025, art. 10 |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/valores-legales-oscuro.svg">
  <img src="../diagramas/valores-legales.svg" alt="Valores legales que cambian entre 2025 y 2027: salario mínimo, auxilio de transporte, jornada semanal, recargo dominical e inicio de la noche.">
</picture>

## Detalles que importan

- **El salario mínimo y el auxilio de transporte son de cada año.** El mínimo se fija para cada año (Ley 278 de 1996, art. 8) y el auxilio se decreta con él. Cada valor rige solo en el año en que empieza. Si se pide un día de un año sin decreto cargado, la respuesta es el error `FaltaDecreto` («falta el salario mínimo de 2027…»). Un periodo que cruza el 1 de enero se parte ese día, así que enero nunca se paga con los valores de diciembre. Cuando sale el decreto, se agrega una línea al archivo; mientras sale una versión nueva de la librería, la empresa puede cargar su propia tabla con `Vigencias::desde_csv`.
- **La noche desde las 19:00** rige «seis (6) meses después de la sanción» de la Ley 2466, que se sancionó el 25 de junio de 2025 (art. 10, parágrafo 2).
- **El recargo dominical** sube en fechas fijas. La Ley 2466 dice que el empleador «podrá» aplicarlo de manera gradual, así que puede adoptar el 100 % antes. Igual pasa con la jornada en la Ley 2101. Una empresa que lo hizo carga su propia tabla con `Vigencias::desde_csv`.
- **El divisor de la hora** (`Tramo::divisor_hora`) es la jornada semanal ÷ 6 días × 30 días: 240 con 48 h, 220 con 44 h y 210 con 42 h. La ley fija la jornada, no el divisor; esta es la convención con la que se paga.

## Para pruebas

`Vigencias::desde_csv` lee una tabla con el mismo formato. Así cada grupo de pruebas puede usar valores inventados sin tocar los oficiales. Una línea sin norma se rechaza.

Pruebas en `tests/casos/vigencias.rs`.
