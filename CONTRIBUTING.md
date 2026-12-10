# Contribuir

Las contribuciones son bienvenidas mediante *Pull Requests*. Para poder mantener el esquema de doble licencia del proyecto, al enviar un aporte aceptas firmar nuestro acuerdo de contribución ([CLA](CLA.md)), conservando siempre los derechos de autor sobre tu código.

## Una regla nueva o corregida

Cada cambio en una regla trae tres cosas:

1. **La norma:** ley, decreto o artículo que la respalda, en el documento de [`docs/reglas/`](docs/reglas).
2. **Ejemplos resueltos:** al menos un caso normal y uno en el límite.
3. **Pruebas:** cada ejemplo del documento como prueba en [`tests/casos/`](tests/casos).

Si la norma admite más de una lectura, el documento dice cuál usa el motor y por qué.

## Un valor de un año nuevo

Agrega una línea en [`parametros/legales.csv`](parametros/legales.csv) con el concepto, la fecha desde la que rige, el valor y la norma que lo fija, y una prueba que lo use.

## Antes de enviar

```sh
cargo fmt
cargo test
```
