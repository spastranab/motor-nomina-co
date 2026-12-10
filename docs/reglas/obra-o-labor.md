# Obra o labor

CST art. 46, modificado por la Ley 2466 de 2025, art. 6: el contrato por obra o labor «deberá celebrarse por escrito y en él deberá indicarse, de forma precisa y detallada, la obra o labor contratada».

## Las reglas

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagramas/obra-o-labor-oscuro.svg">
  <img src="../diagramas/obra-o-labor.svg" alt="Obra o labor: sigue vigente hasta que termina la obra; pasa a indefinido desde el inicio si la obra no quedó descrita o si la persona sigue trabajando en la misma obra.">
</picture>

La rama punteada, la obra nueva pactada por escrito, todavía no está en la librería.


- **Sin la obra descrita**, el contrato «se entenderá celebrado a término indefinido desde el inicio de la relación laboral». En la librería, una descripción vacía hace que `estado_al` dé `Modalidad::Indefinido`.
- **Si la persona sigue trabajando después de terminar la obra** (`Evento::FinDeLaObra` sin terminación ese día), pasa lo mismo, salvo que se pacte por escrito una obra nueva y diferente.
- **Vacaciones y prestaciones** se pagan en proporción al tiempo laborado (parágrafo 1). Eso llega con las prestaciones.

Pruebas en `tests/casos/contrato.rs`.
