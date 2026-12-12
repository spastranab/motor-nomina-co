//! 1. El contrato y su estado: un término fijo con un otrosí, visto en una fecha.
//!
//! cargo run --example estado_del_contrato

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    // Término fijo de 90 días con un otrosí.
    let mut contrato =
        Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    contrato.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })?;

    // ¿Cómo está el contrato hoy?
    println!("{}", contrato.estado_al(fecha(2026, 7, 20)));
    Ok(())
}
