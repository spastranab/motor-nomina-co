//! Dos terminaciones: un término fijo que no se renueva y una renuncia a
//! mitad de quincena.
//!
//! cargo run --example terminaciones

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    // No renovar: notificación a tiempo y terminación por vencimiento.
    let mut fijo =
        Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    fijo.registrar(Evento::NotificacionDeNoRenovacion {
        fecha: fecha(2026, 4, 20),
    })?;
    fijo.registrar(Evento::Terminacion {
        fecha: fecha(2026, 5, 30),
        motivo: MotivoRetiro::VencimientoDelPlazo,
    })?;
    println!("{}", fijo.estado_al(fecha(2026, 6, 1)));
    dias_pagados(&fijo, Quincena::segunda(2026, 5))?;

    // Renuncia el 7 de agosto: la quincena paga del 1 al 7.
    let mut indefinido = Contrato::indefinido(fecha(2026, 2, 1)).con_salario(pesos(2_500_000));
    indefinido.registrar(Evento::Terminacion {
        fecha: fecha(2026, 8, 7),
        motivo: MotivoRetiro::Renuncia,
    })?;
    println!("{}", indefinido.estado_al(fecha(2026, 8, 10)));
    dias_pagados(&indefinido, Quincena::primera(2026, 8))?;
    Ok(())
}

fn dias_pagados(contrato: &Contrato, quincena: Periodo) -> Result<(), Error> {
    let tramos = contrato.tramos(quincena, Vigencias::oficiales())?;
    let dias: u32 = tramos.iter().map(|t| t.dias).sum();
    let ultimo = tramos.last().map(|t| t.hasta.corta()).unwrap_or_default();
    println!(
        "Quincena del {} al {}: se pagan {dias} días, hasta el {ultimo}.\n",
        quincena.desde.corta(),
        quincena.hasta.corta()
    );
    Ok(())
}
