//! Qué contratos a término fijo hay que decidir: varios contratos, una fecha.
//!
//! cargo run --example vencimientos

use motor_nomina_co::prelude::*;

fn main() -> Result<(), Error> {
    let hoy = fecha(2026, 12, 10);

    let mut notificado = Contrato::termino_fijo(fecha(2026, 10, 1), Duracion::dias(90));
    notificado.registrar(Evento::NotificacionDeNoRenovacion {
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
        ("104", notificado),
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
                limite_notificacion,
                faltan,
            }) => format!(
                "POR DECIDIR: vence el {}, notificar a más tardar el {} (faltan {faltan} días)",
                vence.corta(),
                limite_notificacion.corta()
            ),
            Some(Vencimiento::Tarde {
                vence,
                limite_notificacion,
            }) => format!(
                "tarde: vence el {} y la notificación era hasta el {}; se renueva",
                vence.corta(),
                limite_notificacion.corta()
            ),
            Some(Vencimiento::Notificado { vence }) => {
                format!("notificado: termina el {}, liquidar", vence.corta())
            }
        };
        println!("- contrato {codigo}, {}: {semaforo}", estado.modalidad);
    }
    Ok(())
}
