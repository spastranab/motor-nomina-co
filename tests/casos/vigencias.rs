use motor_nomina_co::vigencias::{Concepto, Hora};
use motor_nomina_co::{fecha, pesos, Error, Vigencias};

#[test]
fn salario_minimo_y_auxilio_por_anio() {
    let v = Vigencias::oficiales();
    assert_eq!(
        v.salario_minimo(fecha(2025, 12, 31)).unwrap().valor,
        pesos(1_423_500)
    );
    let smmlv = v.salario_minimo(fecha(2026, 1, 1)).unwrap();
    assert_eq!(smmlv.valor, pesos(1_750_905));
    assert!(smmlv.fuente.contains("Decreto 1469 de 2025"));
    assert_eq!(
        v.auxilio_transporte(fecha(2026, 6, 1)).unwrap().valor,
        pesos(249_095)
    );
}

#[test]
fn la_jornada_baja_a_42_horas_el_15_de_julio_de_2026() {
    let v = Vigencias::oficiales();
    assert_eq!(v.jornada_semanal(fecha(2026, 7, 14)).unwrap().valor, 44);
    let j = v.jornada_semanal(fecha(2026, 7, 15)).unwrap();
    assert_eq!(j.valor, 42);
    assert!(j.fuente.contains("Ley 2101 de 2021"));
    assert_eq!(v.jornada_semanal(fecha(2023, 7, 14)).unwrap().valor, 48);
    assert_eq!(v.jornada_semanal(fecha(2023, 7, 15)).unwrap().valor, 47);
}

#[test]
fn el_recargo_dominical_sube_el_1_de_julio() {
    let v = Vigencias::oficiales();
    assert_eq!(v.recargo_dominical(fecha(2025, 6, 30)).unwrap().valor, 75);
    assert_eq!(v.recargo_dominical(fecha(2025, 7, 1)).unwrap().valor, 80);
    assert_eq!(v.recargo_dominical(fecha(2026, 6, 30)).unwrap().valor, 80);
    let r = v.recargo_dominical(fecha(2026, 7, 1)).unwrap();
    assert_eq!(r.valor, 90);
    assert!(r.fuente.contains("Ley 2466 de 2025 art. 14"));
    assert_eq!(v.recargo_dominical(fecha(2027, 7, 1)).unwrap().valor, 100);
}

#[test]
fn la_noche_empieza_a_las_19_desde_el_25_de_diciembre_de_2025() {
    let v = Vigencias::oficiales();
    assert_eq!(
        v.inicio_noche(fecha(2025, 12, 24)).unwrap().valor,
        Hora::new(21, 0).unwrap()
    );
    assert_eq!(
        v.inicio_noche(fecha(2025, 12, 25)).unwrap().valor,
        Hora::new(19, 0).unwrap()
    );
}

#[test]
fn cambios_dentro_de_un_periodo() {
    let v = Vigencias::oficiales();
    // En la primera quincena de julio de 2026 cambia la jornada el 15. El
    // recargo dominical cambia el 1, que es el inicio: no parte la quincena.
    let c = v.cambios(fecha(2026, 7, 1), fecha(2026, 7, 15));
    assert_eq!(c.len(), 1);
    assert_eq!(
        (c[0].fecha, c[0].concepto),
        (fecha(2026, 7, 15), Concepto::JornadaSemanal)
    );
    assert_eq!(c[0].valor, "42 h");
    let del_dia = v.cambios_del_dia(fecha(2026, 7, 1));
    assert_eq!(del_dia.len(), 1);
    assert_eq!(del_dia[0].valor, "90 %");
}

#[test]
fn sin_valor_antes_de_los_datos() {
    let e = Vigencias::oficiales()
        .salario_minimo(fecha(2022, 12, 31))
        .unwrap_err();
    assert!(matches!(e, Error::SinVigencia { .. }));
}

#[test]
fn una_tabla_propia_con_valores_inventados() {
    let v = Vigencias::desde_csv(
        "# prueba\n\
         salario_minimo,2030-01-01,1500000,valor inventado\n\
         recargo_dominical,2030-01-01,90,valor inventado\n",
    )
    .unwrap();
    assert_eq!(
        v.salario_minimo(fecha(2030, 5, 1)).unwrap().valor,
        pesos(1_500_000)
    );
    assert!(v.jornada_semanal(fecha(2030, 5, 1)).is_err());
}

#[test]
fn la_tabla_rechaza_lineas_mal_hechas() {
    let mal = |t: &str| Vigencias::desde_csv(t).unwrap_err();
    assert!(matches!(
        mal("bono,2026-01-01,1,x"),
        Error::ArchivoVigencias { linea: 1, .. }
    ));
    assert!(matches!(
        mal("salario_minimo,2026-02-30,1,x"),
        Error::ArchivoVigencias { .. }
    ));
    assert!(matches!(
        mal("salario_minimo,2026-01-01,-5,x"),
        Error::ArchivoVigencias { .. }
    ));
    assert!(matches!(
        mal("inicio_noche,2026-01-01,25:00,x"),
        Error::ArchivoVigencias { .. }
    ));
    // Sin norma no hay valor.
    assert!(matches!(
        mal("salario_minimo,2026-01-01,1"),
        Error::ArchivoVigencias { .. }
    ));
    assert!(matches!(
        mal("salario_minimo,2026-01-01,1,"),
        Error::ArchivoVigencias { .. }
    ));
    // Dos valores desde la misma fecha.
    assert!(matches!(
        mal("salario_minimo,2026-01-01,1,x\nsalario_minimo,2026-01-01,2,y"),
        Error::ArchivoVigencias { .. }
    ));
}

#[test]
fn el_minimo_de_un_anio_no_sirve_para_el_siguiente() {
    // El decreto de 2027 todavía no está: preguntar por enero de 2027 es un
    // error, no el mínimo de 2026.
    let v = Vigencias::oficiales();
    let e = v.salario_minimo(fecha(2027, 1, 5)).unwrap_err();
    assert_eq!(
        e,
        Error::FaltaDecreto {
            concepto: "salario mínimo",
            anio: 2027,
            anterior: fecha(2026, 1, 1)
        }
    );
    assert!(e.to_string().starts_with("falta el salario mínimo de 2027"));
    assert!(matches!(
        v.auxilio_transporte(fecha(2027, 1, 5)),
        Err(Error::FaltaDecreto { anio: 2027, .. })
    ));

    // Lo que fija la ley con fecha sí sigue: la jornada de 42 horas y el
    // dominical al 100 % desde el 1 de julio de 2027.
    assert_eq!(v.jornada_semanal(fecha(2027, 1, 5)).unwrap().valor, 42);
    assert_eq!(v.recargo_dominical(fecha(2027, 7, 1)).unwrap().valor, 100);
}

#[test]
fn con_el_decreto_cargado_el_anio_nuevo_funciona() {
    let texto = format!(
        "{}\nsalario_minimo,2027-01-01,1900000,valor inventado\n\
         auxilio_transporte,2027-01-01,270000,valor inventado\n",
        include_str!("../../parametros/legales.csv")
    );
    let v = Vigencias::desde_csv(&texto).unwrap();
    assert_eq!(
        v.salario_minimo(fecha(2027, 1, 5)).unwrap().valor,
        pesos(1_900_000)
    );
    assert_eq!(
        v.salario_minimo(fecha(2026, 12, 31)).unwrap().valor,
        pesos(1_750_905)
    );
}
