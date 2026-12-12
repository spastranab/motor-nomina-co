//! 3. Sueldo y auxilio de transporte de cada tramo de la quincena.
//!
//! cargo run --example sueldo_y_auxilio

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    // El mismo contrato: $2.000.000 y un otrosí a $2.400.000 desde el 10 de julio.
    let mut contrato =
        Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    contrato.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })?;

    // ¿Cuánto se gana en la quincena? El redondeo lo elige quien usa la librería.
    let quincena = Quincena::primera(2026, 7);
    let devengos = contrato.devengos(quincena, Vigencias::oficiales(), Redondeo::SinRedondeo)?;
    for l in &devengos.lineas {
        println!(
            "- {} del {} al {}: {} ÷ 30 × {} = {} ({})",
            l.concepto,
            l.desde.corta(),
            l.hasta.corta(),
            l.base,
            l.dias,
            l.valor,
            l.norma
        );
    }
    println!(
        "Total: sueldo {}, auxilio de transporte {}",
        devengos.total(Concepto::Sueldo),
        devengos.total(Concepto::AuxilioTransporte)
    );
    Ok(())
}
