use motor_nomina_co::prelude::*;

fn fijo_90_dias() -> Contrato {
    Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000))
}

#[test]
fn renovacion_automatica_sin_notificacion() {
    // Sin notificación con 30 días de antelación, la ley lo renueva.
    let c = fijo_90_dias();

    let e = c.estado_al(fecha(2026, 5, 15));
    assert_eq!(
        (e.situacion, e.prorrogas, e.fin_previsto),
        (Situacion::Vigente, 0, Some(fecha(2026, 5, 30)))
    );

    let e = c.estado_al(fecha(2026, 7, 15));
    assert_eq!(
        (e.situacion, e.prorrogas, e.fin_previsto),
        (Situacion::Vigente, 1, Some(fecha(2026, 8, 30)))
    );
    assert_eq!(e.modalidad, Modalidad::TerminoFijo);
    assert_eq!(e.tope, Some(fecha(2030, 2, 28)));
    assert!(e.razones[0].texto.contains("a más tardar el 30-abr-2026"));
    assert!(e.razones[0].norma.contains("Ley 2466 de 2025 art. 6"));
}

#[test]
fn tres_prorrogas_iguales_y_la_cuarta_de_un_anio() {
    let c = fijo_90_dias();
    let fines: Vec<_> = [
        fecha(2026, 7, 1),
        fecha(2026, 10, 1),
        fecha(2027, 1, 1),
        fecha(2027, 6, 1),
        fecha(2028, 6, 1),
        fecha(2029, 6, 1),
    ]
    .iter()
    .map(|d| {
        let e = c.estado_al(*d);
        (e.prorrogas, e.fin_previsto.unwrap())
    })
    .collect();
    assert_eq!(
        fines,
        [
            (1, fecha(2026, 8, 30)),
            (2, fecha(2026, 11, 30)),
            (3, fecha(2027, 2, 28)),
            (4, fecha(2028, 2, 29)),
            (5, fecha(2029, 2, 28)),
            (6, fecha(2030, 2, 28)),
        ]
    );
}

#[test]
fn despues_de_4_anios_es_indefinido() {
    let e = fijo_90_dias().estado_al(fecha(2030, 3, 1));
    assert_eq!(e.situacion, Situacion::Vigente);
    assert_eq!(e.modalidad, Modalidad::Indefinido);
    assert_eq!(e.fin_previsto, None);
    assert!(e.razones.last().unwrap().texto.contains("tope de 4 años"));
}

#[test]
fn un_fijo_pactado_por_mas_de_4_anios_es_indefinido_desde_el_inicio() {
    let c = Contrato::termino_fijo_hasta(fecha(2026, 1, 1), fecha(2030, 12, 31)).unwrap();
    let e = c.estado_al(fecha(2026, 2, 1));
    assert_eq!(e.modalidad, Modalidad::Indefinido);
    assert_eq!(e.fin_previsto, None);
}

#[test]
fn contratos_vigentes_cuentan_el_tope_desde_la_ley() {
    // Fijo de un año firmado antes de la Ley 2466: el tope de 4 años se
    // cuenta desde el 25 de junio de 2025, así que va hasta el 24 de junio de 2029.
    let c = Contrato::termino_fijo_hasta(fecha(2024, 1, 1), fecha(2024, 12, 31)).unwrap();
    let e = c.estado_al(fecha(2029, 1, 15));
    assert_eq!(e.tope, Some(fecha(2029, 6, 24)));
    // La prórroga del 2029 llegaría al 31 de diciembre; la ley la corta en el tope.
    assert_eq!(e.fin_previsto, Some(fecha(2029, 6, 24)));
    assert!(e.razones.last().unwrap().texto.contains("no puede pasar el tope"));
    assert_eq!(c.estado_al(fecha(2029, 6, 25)).modalidad, Modalidad::Indefinido);
}

#[test]
fn notificacion_a_tiempo_y_tardia() {
    // Notificación el 30 de abril: justo 30 días antes del 30 de mayo. No se renueva.
    let mut c = fijo_90_dias();
    c.registrar(Evento::NotificacionDeNoRenovacion {
        fecha: fecha(2026, 4, 30),
    })
    .unwrap();
    let e = c.estado_al(fecha(2026, 6, 1));
    assert_eq!(
        e.situacion,
        Situacion::Terminado {
            fecha: fecha(2026, 5, 30),
            motivo: MotivoRetiro::VencimientoDelPlazo
        }
    );
    assert_eq!(e.alertas[0].texto, "falta registrar la terminación");
    assert_eq!(c.ultimo_dia(), Some(fecha(2026, 5, 30)));

    // Notificación el 1 de mayo: un día tarde. Se renueva y queda la alerta.
    let mut c = fijo_90_dias();
    c.registrar(Evento::NotificacionDeNoRenovacion {
        fecha: fecha(2026, 5, 1),
    })
    .unwrap();
    let e = c.estado_al(fecha(2026, 6, 1));
    assert_eq!((e.situacion, e.prorrogas), (Situacion::Vigente, 1));
    assert!(e.alertas[0].texto.contains("llegó tarde"));
}

#[test]
fn alerta_45_dias_antes_del_vencimiento() {
    // Vence el 30 de mayo. El último día para notificar es el 30 de abril, y la
    // alerta empieza 45 días antes del vencimiento: el 15 de abril.
    let c = fijo_90_dias();
    let e = c.estado_al(fecha(2026, 4, 14));
    assert_eq!(
        e.vencimiento,
        Some(Vencimiento::Lejos {
            vence: fecha(2026, 5, 30),
            abre: fecha(2026, 4, 15),
            limite_notificacion: fecha(2026, 4, 30)
        })
    );
    assert!(e.alertas.is_empty());

    let e = c.estado_al(fecha(2026, 4, 15));
    assert!(matches!(
        e.vencimiento,
        Some(Vencimiento::PorDecidir { faltan: 15, .. })
    ));
    assert_eq!(e.alertas.len(), 1);
    let texto = &e.alertas[0].texto;
    assert!(
        texto.contains("notificar a más tardar el 30-abr-2026 (faltan 15 días)"),
        "{texto}"
    );
    assert!(
        texto.contains("se renueva por un término igual hasta el 30-ago-2026"),
        "{texto}"
    );

    let e = c.estado_al(fecha(2026, 4, 30));
    assert!(matches!(
        e.vencimiento,
        Some(Vencimiento::PorDecidir { faltan: 0, .. })
    ));
    assert!(e.alertas[0].texto.contains("hoy es el último día"));
    let e = c.estado_al(fecha(2026, 5, 1));
    assert!(matches!(e.vencimiento, Some(Vencimiento::Tarde { .. })));

    // Pasado el último día sin notificación: ya se va a renovar.
    let e = c.estado_al(fecha(2026, 5, 5));
    assert!(matches!(e.vencimiento, Some(Vencimiento::Tarde { .. })));
    assert!(e.alertas[0]
        .texto
        .contains("ya pasó el último día para notificar (30-abr-2026)"));

    // Con la notificación hecha, la alerta desaparece.
    let mut c = fijo_90_dias();
    c.registrar(Evento::NotificacionDeNoRenovacion {
        fecha: fecha(2026, 4, 20),
    })
    .unwrap();
    let e = c.estado_al(fecha(2026, 4, 25));
    assert!(e.alertas.is_empty());
    assert_eq!(
        e.vencimiento,
        Some(Vencimiento::Notificado {
            vence: fecha(2026, 5, 30)
        })
    );
}

#[test]
fn anticipacion_de_la_empresa() {
    // Una empresa que quiere decidir con 60 días.
    let c = fijo_90_dias().con_anticipacion_de_notificacion(60);
    assert!(c.estado_al(fecha(2026, 3, 30)).alertas.is_empty());
    assert_eq!(c.estado_al(fecha(2026, 3, 31)).alertas.len(), 1);
}

#[test]
fn alerta_en_el_ultimo_periodo_antes_del_tope() {
    // Un año desde el 1 de marzo de 2026: la tercera prórroga llega al tope
    // el 28 de febrero de 2030. Ahí no hay renovación posible.
    let c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::meses(12));
    let e = c.estado_al(fecha(2030, 1, 20));
    assert_eq!(e.fin_previsto, Some(fecha(2030, 2, 28)));
    assert!(
        e.alertas[0].texto.contains("es el tope de 4 años"),
        "{}",
        e.alertas[0].texto
    );
}

#[test]
fn terminar_por_vencimiento_sin_notificacion_es_despido() {
    let mut c = fijo_90_dias();
    c.registrar(Evento::Terminacion {
        fecha: fecha(2026, 5, 30),
        motivo: MotivoRetiro::VencimientoDelPlazo,
    })
    .unwrap();
    let e = c.estado_al(fecha(2026, 6, 1));
    assert!(matches!(e.situacion, Situacion::Terminado { .. }));
    assert!(e.alertas[0].texto.contains("despido sin justa causa"));
    assert!(e.alertas[0].norma.contains("64"));
}

#[test]
fn obra_o_labor() {
    // Sin la obra descrita: indefinido desde el inicio.
    let e = Contrato::obra_o_labor(fecha(2026, 2, 1), "  ").estado_al(fecha(2026, 3, 1));
    assert_eq!(e.modalidad, Modalidad::Indefinido);

    // Termina con la obra.
    let mut c = Contrato::obra_o_labor(fecha(2026, 2, 1), "Montaje eléctrico de la bodega 3");
    c.registrar(Evento::FinDeLaObra {
        fecha: fecha(2026, 5, 31),
    })
    .unwrap();
    assert_eq!(
        c.estado_al(fecha(2026, 5, 1)).fin_previsto,
        Some(fecha(2026, 5, 31))
    );
    let mut terminado = c.clone();
    terminado
        .registrar(Evento::Terminacion {
            fecha: fecha(2026, 5, 31),
            motivo: MotivoRetiro::FinDeLaObra,
        })
        .unwrap();
    assert_eq!(
        terminado.estado_al(fecha(2026, 6, 10)).modalidad,
        Modalidad::ObraOLabor
    );

    // La obra terminó y la persona siguió trabajando: indefinido desde el inicio.
    let e = c.estado_al(fecha(2026, 6, 10));
    assert_eq!(
        (e.situacion, e.modalidad),
        (Situacion::Vigente, Modalidad::Indefinido)
    );
}

#[test]
fn contrato_firmado_que_nunca_empezo() {
    // Se firmó y nunca empezó: no tiene ningún día de vigencia.
    let mut c = Contrato::indefinido(fecha(2026, 9, 1)).con_salario(pesos(1_800_000));
    c.registrar(Evento::Anulacion).unwrap();
    assert_eq!(c.estado_al(fecha(2026, 9, 15)).situacion, Situacion::Anulado);
    assert!(c
        .tramos(Periodo::mes(2026, 9), Vigencias::oficiales())
        .unwrap()
        .is_empty());
    assert!(c
        .registrar(Evento::Otrosi {
            desde: fecha(2026, 9, 2),
            salario: pesos(1_900_000)
        })
        .is_err());

    // Uno que ya tuvo un otrosí sí empezó: no se anula, se termina.
    let mut c = Contrato::indefinido(fecha(2026, 9, 1));
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 9, 10),
        salario: pesos(1_900_000),
    })
    .unwrap();
    assert!(c.registrar(Evento::Anulacion).is_err());
}

#[test]
fn el_orden_de_los_hechos() {
    let mut c = Contrato::indefinido(fecha(2026, 3, 1));
    // Nada antes del inicio.
    assert!(c
        .registrar(Evento::Otrosi {
            desde: fecha(2026, 2, 1),
            salario: pesos(2_000_000)
        })
        .is_err());
    // La notificación de no renovación es del término fijo.
    assert!(c
        .registrar(Evento::NotificacionDeNoRenovacion {
            fecha: fecha(2026, 4, 1)
        })
        .is_err());
    // Nada después de terminar.
    c.registrar(Evento::Terminacion {
        fecha: fecha(2026, 6, 30),
        motivo: MotivoRetiro::Renuncia,
    })
    .unwrap();
    assert!(c
        .registrar(Evento::Otrosi {
            desde: fecha(2026, 7, 1),
            salario: pesos(2_000_000)
        })
        .is_err());
    assert_eq!(
        c.estado_al(fecha(2026, 7, 1)).situacion,
        Situacion::Terminado {
            fecha: fecha(2026, 6, 30),
            motivo: MotivoRetiro::Renuncia
        }
    );
    assert_eq!(c.estado_al(fecha(2026, 2, 1)).situacion, Situacion::NoIniciado);
}

#[test]
fn un_fijo_en_meses_se_renueva_por_meses() {
    // Seis meses desde el 1 de marzo: hasta el 31 de agosto, y renovado hasta
    // el último día de febrero.
    let c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::meses(6));
    assert_eq!(
        c.estado_al(fecha(2026, 3, 1)).fin_previsto,
        Some(fecha(2026, 8, 31))
    );
    assert_eq!(
        c.estado_al(fecha(2026, 9, 1)).fin_previsto,
        Some(fecha(2027, 2, 28))
    );
    // Un año escrito del 1 de enero al 31 de diciembre se renueva al 31 de diciembre.
    let c = Contrato::termino_fijo_hasta(fecha(2026, 1, 1), fecha(2026, 12, 31)).unwrap();
    assert_eq!(
        c.estado_al(fecha(2027, 1, 1)).fin_previsto,
        Some(fecha(2027, 12, 31))
    );
}
