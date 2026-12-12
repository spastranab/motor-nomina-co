//! 3. Sueldo y auxilio de transporte: los casos en que no hay auxilio.
//!
//! cargo run --example sin_auxilio

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    let inicio = fecha(2026, 1, 1);
    let quincena = Quincena::primera(2026, 9);

    // Salario de más de 2 mínimos ($3.501.810 en 2026).
    let alto = Contrato::indefinido(inicio).con_salario(pesos(4_000_000));

    // Salario integral: 13 salarios mínimos.
    let integral = Contrato::indefinido(inicio)
        .con_salario(pesos(22_761_765))
        .integral();

    // El empleador da el transporte desde el 1 de agosto y deja de darlo el 11 de septiembre.
    let mut transporte = Contrato::indefinido(inicio).con_salario(pesos(2_000_000));
    transporte.registrar(Evento::TransporteDelEmpleador {
        desde: fecha(2026, 8, 1),
    })?;
    transporte.registrar(Evento::FinTransporteDelEmpleador {
        desde: fecha(2026, 9, 11),
    })?;

    for (caso, contrato) in [
        ("Salario de $4.000.000", alto),
        ("Salario integral", integral),
        ("Transporte del empleador", transporte),
    ] {
        let devengos = contrato.devengos(quincena, Vigencias::oficiales(), Redondeo::SinRedondeo)?;
        println!("{caso}:");
        for s in &devengos.sin_auxilio {
            println!(
                "- sin auxilio del {} al {}: {} ({})",
                s.desde.corta(),
                s.hasta.corta(),
                s.motivo,
                s.norma
            );
        }
        for l in devengos
            .lineas
            .iter()
            .filter(|l| l.concepto == Concepto::AuxilioTransporte)
        {
            println!(
                "- auxilio del {} al {}: {} ÷ 30 × {} = {}",
                l.desde.corta(),
                l.hasta.corta(),
                l.base,
                l.dias,
                l.valor
            );
        }
    }
    Ok(())
}
