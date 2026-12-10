use motor_nomina_co::prelude::*;
use motor_nomina_co::vigencias::Hora;

fn vig() -> &'static Vigencias {
    Vigencias::oficiales()
}

#[test]
fn la_primera_quincena_de_julio_de_2026_tiene_tres_tramos() {
    let mut c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 7, 10),
        salario: pesos(2_400_000),
    })
    .unwrap();
    let t = c.tramos(Quincena::primera(2026, 7), vig()).unwrap();

    let resumen: Vec<_> = t
        .iter()
        .map(|t| {
            (
                t.desde.dia(),
                t.hasta.dia(),
                t.dias,
                t.salario,
                t.divisor_hora(),
                t.recargo_dominical.valor,
            )
        })
        .collect();
    assert_eq!(
        resumen,
        [
            (1, 9, 9, pesos(2_000_000), 220, 90),
            (10, 14, 5, pesos(2_400_000), 220, 90),
            (15, 15, 1, pesos(2_400_000), 210, 90),
        ]
    );
    assert!(t
        .iter()
        .all(|t| t.inicio_noche.valor == Hora::new(19, 0).unwrap()));
    assert_eq!(t[0].domingos, [fecha(2026, 7, 5)]);
    assert_eq!(t[1].domingos, [fecha(2026, 7, 12)]);
    assert!(t.iter().all(|t| t.festivos.is_empty()));

    // Por qué empieza cada tramo.
    assert_eq!(t[0].causas[0], "inicio del periodo");
    assert!(t[0].causas[1].starts_with("recargo dominical y festivo: 90 %"));
    assert_eq!(t[1].causas, ["otrosí: salario $2.400.000"]);
    assert!(t[2].causas[0].starts_with("jornada máxima semanal: 42 h"));
}

#[test]
fn cada_dia_con_su_salario() {
    // $2.000.000 hasta el día 9 y $2.400.000 desde el 10: 9 días con uno y
    // 6 con el otro.
    let mut c = Contrato::indefinido(fecha(2025, 1, 1)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Otrosi {
        desde: fecha(2026, 9, 10),
        salario: pesos(2_400_000),
    })
    .unwrap();
    let t = c.tramos(Quincena::primera(2026, 9), vig()).unwrap();
    assert_eq!(
        t.iter().map(|t| (t.dias, t.salario)).collect::<Vec<_>>(),
        [(9, pesos(2_000_000)), (6, pesos(2_400_000))]
    );
}

#[test]
fn el_minimo_sube_solo_cada_enero() {
    let c = Contrato::indefinido(fecha(2025, 3, 1));
    let dic = c.tramos(Quincena::segunda(2025, 12), vig()).unwrap();
    // La noche empieza a las 19:00 desde el 25 de diciembre de 2025: dos tramos.
    assert_eq!(dic.len(), 2);
    assert_eq!((dic[0].desde.dia(), dic[0].hasta.dia(), dic[0].dias), (16, 24, 9));
    assert_eq!((dic[1].desde.dia(), dic[1].hasta.dia(), dic[1].dias), (25, 31, 6));
    assert_eq!(dic[0].inicio_noche.valor, Hora::new(21, 0).unwrap());
    assert_eq!(dic[1].inicio_noche.valor, Hora::new(19, 0).unwrap());
    assert_eq!(dic[1].festivos[0].nombre, "Navidad");
    assert_eq!(dic[1].salario, pesos(1_423_500));

    let ene = c.tramos(Quincena::primera(2026, 1), vig()).unwrap();
    assert_eq!(ene[0].salario, pesos(1_750_905));
}

#[test]
fn un_salario_fijo_que_queda_bajo_el_nuevo_minimo() {
    let c = Contrato::indefinido(fecha(2025, 3, 1)).con_salario(pesos(1_423_500));
    assert!(c.tramos(Quincena::segunda(2025, 12), vig()).is_ok());
    let e = c.tramos(Quincena::primera(2026, 1), vig()).unwrap_err();
    assert!(matches!(e, Error::SalarioBajoMinimo { desde, .. } if desde == fecha(2026, 1, 1)));
    assert!(e.to_string().contains("CST arts. 145 y 147"));
}

#[test]
fn el_integral_debe_ser_de_13_minimos() {
    // 13 × $1.750.905 = $22.761.765 en 2026.
    let bajo = Contrato::indefinido(fecha(2026, 1, 1))
        .con_salario(pesos(20_000_000))
        .integral();
    let e = bajo.tramos(Quincena::primera(2026, 2), vig()).unwrap_err();
    assert!(matches!(e, Error::IntegralBajoMinimo { minimo, .. } if minimo == pesos(22_761_765)));
    let bien = Contrato::indefinido(fecha(2026, 1, 1))
        .con_salario(pesos(23_000_000))
        .integral();
    assert!(bien.tramos(Quincena::primera(2026, 2), vig()).is_ok());
}

#[test]
fn solo_los_dias_en_que_rige_el_contrato() {
    // Empieza el 10: el primer tramo dice por qué.
    let c = Contrato::indefinido(fecha(2026, 9, 10)).con_salario(pesos(2_000_000));
    let t = c.tramos(Quincena::primera(2026, 9), vig()).unwrap();
    assert_eq!((t[0].desde.dia(), t[0].dias), (10, 6));
    assert_eq!(t[0].causas[0], "inicio del contrato");

    // Termina el 12 por renuncia: la quincena llega hasta el 12.
    let mut c = Contrato::indefinido(fecha(2026, 1, 1)).con_salario(pesos(2_000_000));
    c.registrar(Evento::Terminacion {
        fecha: fecha(2026, 9, 12),
        motivo: MotivoRetiro::Renuncia,
    })
    .unwrap();
    let t = c.tramos(Quincena::primera(2026, 9), vig()).unwrap();
    assert_eq!((t[0].hasta.dia(), t[0].dias), (12, 12));
    assert!(c.tramos(Quincena::segunda(2026, 9), vig()).unwrap().is_empty());

    // Un fijo que venció con notificación a tiempo no tiene días después del vencimiento.
    let mut c = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90)).con_salario(pesos(2_000_000));
    c.registrar(Evento::NotificacionDeNoRenovacion {
        fecha: fecha(2026, 4, 20),
    })
    .unwrap();
    let t = c.tramos(Periodo::mes(2026, 5), vig()).unwrap();
    assert_eq!(t.last().unwrap().hasta, fecha(2026, 5, 30));
    assert!(c.tramos(Quincena::primera(2026, 6), vig()).unwrap().is_empty());
}

#[test]
fn la_segunda_quincena_de_febrero_vale_15_dias() {
    let c = Contrato::indefinido(fecha(2026, 1, 1)).con_salario(pesos(2_000_000));
    let t = c.tramos(Quincena::segunda(2026, 2), vig()).unwrap();
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].dias, 15);
    assert_eq!(Quincena::segunda(2026, 2).dias(), 15);
}

#[test]
fn sin_el_decreto_del_anio_no_se_liquida_enero() {
    let c = Contrato::indefinido(fecha(2026, 3, 1)).con_salario(pesos(3_000_000));
    assert!(matches!(
        c.tramos(Quincena::primera(2027, 1), vig()),
        Err(Error::FaltaDecreto { anio: 2027, .. })
    ));
    // Un periodo que cruza el 1 de enero tampoco: enero no se paga con los
    // valores de diciembre.
    let cruza = Periodo::new(fecha(2026, 12, 16), fecha(2027, 1, 15)).unwrap();
    assert!(matches!(
        c.tramos(cruza, vig()),
        Err(Error::FaltaDecreto { anio: 2027, .. })
    ));
    // Diciembre sí.
    assert!(c.tramos(Quincena::segunda(2026, 12), vig()).is_ok());
}

#[test]
fn con_el_decreto_el_periodo_se_parte_el_1_de_enero() {
    let texto = format!(
        "{}\nsalario_minimo,2027-01-01,1900000,valor inventado\n\
         auxilio_transporte,2027-01-01,270000,valor inventado\n",
        include_str!("../../parametros/legales.csv")
    );
    let v = Vigencias::desde_csv(&texto).unwrap();
    let c = Contrato::indefinido(fecha(2026, 3, 1));
    let cruza = Periodo::new(fecha(2026, 12, 16), fecha(2027, 1, 15)).unwrap();
    let t = c.tramos(cruza, &v).unwrap();
    assert_eq!(t.len(), 2);
    assert_eq!(
        (t[0].hasta, t[0].salario),
        (fecha(2026, 12, 31), pesos(1_750_905))
    );
    assert_eq!((t[1].desde, t[1].salario), (fecha(2027, 1, 1), pesos(1_900_000)));
}
