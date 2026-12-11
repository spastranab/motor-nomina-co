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

    // ¿Cuánto se gana en la quincena? El redondeo lo elige quien usa la librería.
    let devengos = contrato.devengos(quincena, Vigencias::oficiales(), Redondeo::SinRedondeo)?;
    println!();
    println!("Sueldo y auxilio de transporte:");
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
    for s in &devengos.sin_auxilio {
        println!(
            "- sin auxilio de transporte del {} al {}: {} ({})",
            s.desde.corta(),
            s.hasta.corta(),
            s.motivo,
            s.norma
        );
    }
    println!(
        "Total: sueldo {}, auxilio de transporte {}",
        devengos.total(Concepto::Sueldo),
        devengos.total(Concepto::AuxilioTransporte)
    );
    Ok(())
}
