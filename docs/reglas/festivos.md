# Festivos

`festivos::del_anio` calcula los 18 días de fiesta de cualquier año desde 1984.

## La regla (Ley 51 de 1983)

| Festivo | Cuándo |
|---|---|
| Año Nuevo, Día del Trabajo, 20 de julio, 7 de agosto, 8 y 25 de diciembre | En su fecha |
| Jueves y Viernes Santo | Pascua menos 3 y menos 2 días, sin traslado |
| Reyes (6 ene), San José (19 mar), San Pedro y San Pablo (29 jun), Asunción (15 ago), 12 de octubre, Todos los Santos (1 nov), Independencia de Cartagena (11 nov) | Si no caen en lunes, pasan al lunes siguiente |
| Ascensión, Corpus Christi, Sagrado Corazón | Pascua más 39, 60 y 68 días, pasados al lunes siguiente (más 43, 64 y 71) |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/festivos-oscuro.svg">
  <img src="../diagramas/festivos.svg" alt="Los 18 festivos de Colombia según la Ley 51 de 1983: ocho se celebran en su fecha y diez en lunes.">
</picture>

La Pascua se calcula con el algoritmo gregoriano de Meeus, Jones y Butcher.

## Ejemplos

- 2026 tiene 18 festivos. Reyes pasa al lunes 12 de enero y la Ascensión cae el 18 de mayo.
- En 2025 San Pedro y San Pablo (domingo 29 de junio) y el Sagrado Corazón pasaron los dos al lunes 30 de junio: 18 festivos en 17 días. La lista los trae a los dos; el día es uno solo.
- En la primera quincena de julio de 2026 no hay festivos; el 20 de julio cae en la segunda.

Pruebas en `tests/casos/festivos.rs`.
