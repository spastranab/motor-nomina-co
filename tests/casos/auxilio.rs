use motor_nomina_co::prelude::*;

fn vig() -> &'static Vigencias {
    Vigencias::oficiales()
}

fn centavos(c: i64) -> Pesos {
    Pesos::desde_centavos(c)
}

fn devengos(c: &Contrato, periodo: Periodo) -> Devengos {
    c.devengos(periodo, vig(), Redondeo::SinRedondeo).unwrap()
}

fn auxilio(c: &Contrato, periodo: Periodo) -> Pesos {
    devengos(c, periodo).total(Concepto::AuxilioTransporte)
}

fn con_salario(salario: i64) -> Contrato {
    Contrato::indefinido(fecha(2025, 1, 1)).con_salario(pesos(salario))
}

#[test]
fn cada_tramo_lleva_su_parte_del_auxilio() {
    // El contrato del README: tres tramos en la primera quincena de julio.
    let mut c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })
    .unwrap();
    let d = devengos(&c, Quincena::primera(2026, 7));

    let auxilio: Vec<_> = d
        .lineas
        .iter()
        .filter(|l| l.concepto == Concepto::AuxilioTransporte)
        .map(|l| (l.desde.dia(), l.dias, l.base, l.valor))
        .collect();
    assert_eq!(
        auxilio,
        [
            (1, 9, pesos(249_095), centavos(7_472_850)),
            (10, 5, pesos(249_095), centavos(4_151_583)),
            (15, 1, pesos(249_095), centavos(830_317)),
        ]
    );
    assert_eq!(d.total(Concepto::AuxilioTransporte), centavos(12_454_750));
    assert!(d.sin_auxilio.is_empty());
    assert!(d
        .lineas
        .iter()
        .filter(|l| l.concepto == Concepto::AuxilioTransporte)
        .all(|l| l.norma.starts_with("Decreto 1470 de 2025")));
}

#[test]
fn una_quincena_completa_lleva_medio_auxilio() {
    let c = Contrato::indefinido(fecha(2025, 1, 1));
    assert_eq!(auxilio(&c, Quincena::segunda(2026, 1)), centavos(12_454_750));
    assert_eq!(auxilio(&c, Quincena::segunda(2026, 2)), centavos(12_454_750));
    assert_eq!(auxilio(&c, Periodo::mes(2026, 3)), pesos(249_095));
}

#[test]
fn con_salario_de_justo_2_minimos_hay_auxilio() {
    // «hasta dos (2) veces»: $3.501.810 en 2026 queda incluido.
    assert_eq!(
        auxilio(&con_salario(3_501_810), Quincena::primera(2026, 3)),
        centavos(12_454_750)
    );
}

#[test]
fn un_peso_sobre_2_minimos_no_hay_auxilio() {
    let d = devengos(&con_salario(3_501_811), Quincena::primera(2026, 3));
    assert_eq!(d.total(Concepto::AuxilioTransporte), Pesos::CERO);
    assert_eq!(d.sin_auxilio.len(), 1);
    assert_eq!(
        d.sin_auxilio[0].motivo,
        "el salario $3.501.811 pasa de 2 salarios mínimos ($3.501.810)"
    );
    assert!(d.sin_auxilio[0].norma.starts_with("Decreto 1470 de 2025"));
}

#[test]
fn si_un_otrosi_pasa_el_tope_el_auxilio_deja_de_pagarse_desde_ese_dia() {
    // $3.400.000 hasta el 9 de agosto y $3.600.000 desde el 10.
    let mut c = con_salario(3_400_000);
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 8, 10),
        salario: pesos(3_600_000),
    })
    .unwrap();
    let d = devengos(&c, Quincena::primera(2026, 8));
    assert_eq!(d.total(Concepto::Sueldo), pesos(1_740_000));
    assert_eq!(d.total(Concepto::AuxilioTransporte), centavos(7_472_850));
    assert_eq!(d.sin_auxilio.len(), 1);
    assert_eq!(d.sin_auxilio[0].desde, fecha(2026, 8, 10));
    assert_eq!(d.sin_auxilio[0].hasta, fecha(2026, 8, 15));
}

#[test]
fn el_tope_sube_con_el_minimo_de_cada_anio() {
    // $3.000.000 pasa de 2 mínimos de 2025 ($2.847.000) pero no de 2026.
    let c = con_salario(3_000_000);
    assert_eq!(auxilio(&c, Quincena::segunda(2025, 12)), Pesos::CERO);
    assert_eq!(auxilio(&c, Quincena::primera(2026, 1)), centavos(12_454_750));
}

#[test]
fn el_retiro_lleva_auxilio_hasta_el_ultimo_dia() {
    let mut c = con_salario(2_000_000);
    c.registrar(Evento::Terminacion {
        fecha: fecha(2026, 5, 20),
        motivo: MotivoRetiro::Renuncia,
    })
    .unwrap();
    assert_eq!(auxilio(&c, Quincena::segunda(2026, 5)), centavos(4_151_583));
}

#[test]
fn quien_entra_el_31_no_suma_auxilio_ese_mes() {
    let c = Contrato::indefinido(fecha(2026, 3, 31)).con_salario(pesos(2_000_000));
    assert_eq!(auxilio(&c, Quincena::segunda(2026, 3)), Pesos::CERO);
}

#[test]
fn con_salario_integral_no_hay_auxilio() {
    let c = con_salario(22_761_765).integral();
    let d = devengos(&c, Quincena::primera(2026, 4));
    assert_eq!(d.total(Concepto::AuxilioTransporte), Pesos::CERO);
    assert_eq!(d.sin_auxilio[0].norma, "CST art. 132, numeral 2");
}

#[test]
fn al_peso_cada_linea_del_auxilio_se_redondea() {
    let mut c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })
    .unwrap();
    let d = c
        .devengos(Quincena::primera(2026, 7), vig(), Redondeo::AlPeso)
        .unwrap();
    // $74.729 + $41.516 + $8.303.
    assert_eq!(d.total(Concepto::AuxilioTransporte), pesos(124_548));
}

#[test]
fn si_el_empleador_da_el_transporte_no_hay_auxilio() {
    let mut c = con_salario(2_000_000);
    c.registrar(Evento::TransporteDelEmpleador {
        desde: fecha(2026, 8, 1),
    })
    .unwrap();
    let d = devengos(&c, Quincena::primera(2026, 8));
    assert_eq!(d.total(Concepto::Sueldo), pesos(1_000_000));
    assert_eq!(d.total(Concepto::AuxilioTransporte), Pesos::CERO);
    assert_eq!(d.sin_auxilio[0].motivo, "el empleador da el transporte");
    assert_eq!(d.sin_auxilio[0].norma, "Ley 15 de 1959, art. 4");
    // Antes de agosto sí había auxilio.
    assert_eq!(auxilio(&c, Quincena::segunda(2026, 7)), centavos(12_454_750));
}

#[test]
fn el_transporte_del_empleador_parte_la_quincena() {
    // Lo da desde el 1 de agosto y deja de darlo el 11 de septiembre.
    let mut c = con_salario(2_000_000);
    c.registrar(Evento::TransporteDelEmpleador {
        desde: fecha(2026, 8, 1),
    })
    .unwrap();
    c.registrar(Evento::FinTransporteDelEmpleador {
        desde: fecha(2026, 9, 11),
    })
    .unwrap();
    let d = devengos(&c, Quincena::primera(2026, 9));
    assert_eq!(d.tramos.len(), 2);
    assert_eq!(d.tramos[1].causas, ["el empleador deja de dar el transporte"]);
    // Sin auxilio del 1 al 10; con auxilio del 11 al 15: 5 días.
    assert_eq!(d.sin_auxilio.len(), 1);
    assert_eq!(d.sin_auxilio[0].hasta, fecha(2026, 9, 10));
    assert_eq!(d.total(Concepto::AuxilioTransporte), centavos(4_151_583));
    assert_eq!(d.total(Concepto::Sueldo), pesos(1_000_000));
}

#[test]
fn el_transporte_del_empleador_empieza_y_termina_por_turnos() {
    let mut c = con_salario(2_000_000);
    let e = c
        .registrar(Evento::FinTransporteDelEmpleador {
            desde: fecha(2026, 9, 11),
        })
        .unwrap_err();
    assert!(e.to_string().contains("no estaba dando el transporte"));

    c.registrar(Evento::TransporteDelEmpleador {
        desde: fecha(2026, 8, 1),
    })
    .unwrap();
    let e = c
        .registrar(Evento::TransporteDelEmpleador {
            desde: fecha(2026, 10, 1),
        })
        .unwrap_err();
    assert!(e.to_string().contains("ya daba el transporte"));
    // El evento rechazado no queda en la historia.
    assert_eq!(c.eventos().len(), 1);
}
