//! 2. Los tramos de la quincena: qué cambia dentro de un periodo de pago.
//!
//! cargo run --example tramos_de_la_quincena

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    // El mismo contrato: $2.000.000 y un otrosí a $2.400.000 desde el 10 de julio.
    let mut contrato =
        Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    contrato.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })?;

    // ¿Qué cambia dentro de esta quincena?
    let quincena = Quincena::primera(2026, 7);
    println!(
        "Quincena del {} al {}:",
        quincena.desde.corta(),
        quincena.hasta.corta()
    );
    for t in contrato.tramos(quincena, Vigencias::oficiales())? {
        println!(
            "- del {} al {} ({} {}): salario {}, hora ÷ {} ({} h), dominical {} %, noche desde {}",
            t.desde.corta(),
            t.hasta.corta(),
            t.dias,
            if t.dias == 1 { "día" } else { "días" },
            t.salario,
            t.divisor_hora(),
            t.jornada_semanal.valor,
            t.recargo_dominical.valor,
            t.inicio_noche.valor,
        );
        for causa in &t.causas {
            println!("    por qué empieza: {causa}");
        }
        for d in &t.domingos {
            println!("    domingo {}", d.corta());
        }
    }
    Ok(())
}
