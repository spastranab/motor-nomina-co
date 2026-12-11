use motor_nomina_co::prelude::*;

fn vig() -> &'static Vigencias {
    Vigencias::oficiales()
}

fn sueldo(c: &Contrato, periodo: Periodo) -> Pesos {
    c.devengos(periodo, vig(), Redondeo::SinRedondeo)
        .unwrap()
        .total(Concepto::Sueldo)
}

fn centavos(c: i64) -> Pesos {
    Pesos::desde_centavos(c)
}

#[test]
fn cada_tramo_se_paga_con_su_salario() {
    // El contrato del README: $2.000.000 y un otrosí a $2.400.000 desde el 10.
    let mut c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })
    .unwrap();
    let d = c
        .devengos(Quincena::primera(2026, 7), vig(), Redondeo::SinRedondeo)
        .unwrap();

    let lineas: Vec<_> = d
        .lineas
        .iter()
        .filter(|l| l.concepto == Concepto::Sueldo)
        .map(|l| (l.desde.dia(), l.hasta.dia(), l.dias, l.base, l.valor))
        .collect();
    assert_eq!(
        lineas,
        [
            (1, 9, 9, pesos(2_000_000), pesos(600_000)),
            (10, 14, 5, pesos(2_400_000), pesos(400_000)),
            (15, 15, 1, pesos(2_400_000), pesos(80_000)),
        ]
    );
    assert_eq!(d.total(Concepto::Sueldo), pesos(1_080_000));
    assert!(d
        .lineas
        .iter()
        .filter(|l| l.concepto == Concepto::Sueldo)
        .all(|l| l.norma.contains("Resolución 2388 de 2016")));
}

#[test]
fn la_segunda_quincena_vale_15_dias_aunque_el_mes_tenga_31() {
    // Del 16 al 31 de enero son 16 días del calendario y 15 comerciales.
    let c = Contrato::indefinido(fecha(2025, 1, 1));
    assert_eq!(sueldo(&c, Quincena::segunda(2026, 1)), centavos(87_545_250));
}

#[test]
fn la_segunda_quincena_de_febrero_tambien_vale_15_dias() {
    // Del 16 al 28 de febrero son 13 días del calendario y 15 comerciales.
    let c = Contrato::indefinido(fecha(2025, 1, 1));
    assert_eq!(sueldo(&c, Quincena::segunda(2026, 2)), centavos(87_545_250));
}

#[test]
fn el_mes_completo_paga_el_salario_completo() {
    let c = Contrato::indefinido(fecha(2025, 1, 1));
    assert_eq!(sueldo(&c, Periodo::mes(2026, 3)), pesos(1_750_905));
    assert_eq!(sueldo(&c, Periodo::mes(2026, 2)), pesos(1_750_905));
}

#[test]
fn con_salario_minimo_enero_se_paga_con_el_minimo_nuevo() {
    // El contrato pacta el mínimo: sube solo el 1 de enero.
    let c = Contrato::indefinido(fecha(2025, 1, 1));
    assert_eq!(sueldo(&c, Quincena::segunda(2025, 12)), pesos(711_750));
    assert_eq!(sueldo(&c, Quincena::primera(2026, 1)), centavos(87_545_250));
}

#[test]
fn el_retiro_paga_hasta_el_ultimo_dia() {
    // Renuncia con último día el 20 de mayo: del 16 al 20 son 5 días.
    let mut c = Contrato::indefinido(fecha(2025, 1, 1)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Terminacion {
        fecha: fecha(2026, 5, 20),
        motivo: MotivoRetiro::Renuncia,
    })
    .unwrap();
    assert_eq!(sueldo(&c, Quincena::segunda(2026, 5)), centavos(33_333_333));
}

#[test]
fn quien_entra_el_31_no_suma_dias_ese_mes() {
    // El 31 pesa 0: la línea existe y vale $0.
    let c = Contrato::indefinido(fecha(2026, 3, 31)).con_salario(pesos(2_000_000));
    let d = c
        .devengos(Quincena::segunda(2026, 3), vig(), Redondeo::SinRedondeo)
        .unwrap();
    let sueldo: Vec<_> = d
        .lineas
        .iter()
        .filter(|l| l.concepto == Concepto::Sueldo)
        .collect();
    assert_eq!(sueldo.len(), 1);
    assert_eq!(sueldo[0].dias, 0);
    assert_eq!(d.total(Concepto::Sueldo), Pesos::CERO);
}

#[test]
fn el_salario_integral_se_paga_por_dias_igual() {
    // 13 salarios mínimos de 2026.
    let c = Contrato::indefinido(fecha(2025, 1, 1))
        .con_salario(pesos(22_761_765))
        .integral();
    assert_eq!(sueldo(&c, Quincena::primera(2026, 4)), centavos(1_138_088_250));
}

#[test]
fn el_redondeo_lo_elige_quien_usa_la_libreria() {
    let mut c = Contrato::indefinido(fecha(2025, 1, 1)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Terminacion {
        fecha: fecha(2026, 5, 20),
        motivo: MotivoRetiro::Renuncia,
    })
    .unwrap();
    let exacto = c
        .devengos(Quincena::segunda(2026, 5), vig(), Redondeo::SinRedondeo)
        .unwrap();
    let al_peso = c
        .devengos(Quincena::segunda(2026, 5), vig(), Redondeo::AlPeso)
        .unwrap();
    assert_eq!(exacto.total(Concepto::Sueldo), centavos(33_333_333));
    assert_eq!(al_peso.total(Concepto::Sueldo), pesos(333_333));
}

#[test]
fn sin_el_decreto_del_anio_no_hay_sueldo() {
    let c = Contrato::indefinido(fecha(2025, 1, 1));
    let e = c
        .devengos(Quincena::primera(2027, 1), vig(), Redondeo::SinRedondeo)
        .unwrap_err();
    assert!(matches!(e, Error::FaltaDecreto { anio: 2027, .. }));
}
