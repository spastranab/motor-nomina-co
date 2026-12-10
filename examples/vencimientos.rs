//! Qué contratos a término fijo hay que decidir: varios contratos, una fecha.
//!
//! cargo run --example vencimientos

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    let hoy = fecha(2026, 12, 10);

    let mut avisado = Contrato::termino_fijo(fecha(2026, 10, 1), Duracion::dias(90));
    avisado.registrar(Evento::AvisoDeNoRenovar {
        fecha: fecha(2026, 11, 20),
    })?;

    let contratos = [
        (
            "101",
            Contrato::termino_fijo(fecha(2026, 7, 16), Duracion::meses(6)),
        ),
        (
            "102",
            Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::meses(12)),
        ),
        (
            "103",
            Contrato::termino_fijo(fecha(2026, 7, 1), Duracion::meses(6)),
        ),
        ("104", avisado),
        ("105", Contrato::indefinido(fecha(2025, 2, 1))),
    ];

    println!("Vencimientos al {}:", hoy.corta());
    for (codigo, contrato) in &contratos {
        let estado = contrato.estado_al(hoy);
        let semaforo = match estado.vencimiento {
            None => "no vence".to_string(),
            Some(Vencimiento::Lejos { vence, abre, .. }) => {
                format!(
                    "lejos: vence el {}, hay que decidir desde el {}",
                    vence.corta(),
                    abre.corta()
                )
            }
            Some(Vencimiento::PorDecidir {
                vence,
                limite_aviso,
                faltan,
            }) => format!(
                "POR DECIDIR: vence el {}, avisar a más tardar el {} (faltan {faltan} días)",
                vence.corta(),
                limite_aviso.corta()
            ),
            Some(Vencimiento::Tarde { vence, limite_aviso }) => format!(
                "tarde: vence el {} y el aviso era hasta el {}; se renueva",
                vence.corta(),
                limite_aviso.corta()
            ),
            Some(Vencimiento::Avisado { vence }) => {
                format!("avisado: termina el {}, liquidar", vence.corta())
            }
        };
        println!("- contrato {codigo}, {}: {semaforo}", estado.modalidad);
    }
    Ok(())
}
