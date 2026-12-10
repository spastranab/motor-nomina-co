//! El ejemplo del README: un término fijo con un otrosí.
//!
//! cargo run --example contrato_y_quincena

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
