use motor_nomina_co::calendario::{dias, peso, sumar};
use motor_nomina_co::{fecha, Fecha};

#[test]
fn el_31_no_suma_ni_descuenta() {
    // Del 31 de octubre al 5 de noviembre: 5 días, porque el 31 pesa 0.
    assert_eq!(dias(fecha(2026, 10, 31), fecha(2026, 11, 5)), 5);
    // Del 31 al 31: ningún día.
    assert_eq!(dias(fecha(2026, 10, 31), fecha(2026, 10, 31)), 0);
    assert_eq!(peso(fecha(2026, 7, 31)), 0);
    // Un mes de 31 días vale 30.
    assert_eq!(dias(fecha(2026, 1, 1), fecha(2026, 1, 31)), 30);
}

#[test]
fn febrero_completa_30_dias() {
    // La segunda quincena de febrero tiene 15 días: el 28 pesa 3.
    assert_eq!(dias(fecha(2026, 2, 16), fecha(2026, 2, 28)), 15);
    assert_eq!(peso(fecha(2026, 2, 28)), 3);
    // En año bisiesto el 29 pesa 2.
    assert_eq!(dias(fecha(2028, 2, 16), fecha(2028, 2, 29)), 15);
    assert_eq!(peso(fecha(2028, 2, 29)), 2);
    // Una licencia del 20 al 28 de febrero descuenta 11 días: del 20 al 30.
    assert_eq!(dias(fecha(2026, 2, 20), fecha(2026, 2, 28)), 11);
}

#[test]
fn un_anio_son_360_dias() {
    assert_eq!(dias(fecha(2026, 1, 1), fecha(2026, 12, 31)), 360);
    assert_eq!(dias(fecha(2028, 1, 1), fecha(2028, 12, 31)), 360);
}

#[test]
fn rangos_de_los_casos_de_liquidacion() {
    // Contrato del 1 de marzo al 9 de septiembre: 189 días.
    assert_eq!(dias(fecha(2026, 3, 1), fecha(2026, 9, 9)), 189);
    // Del ingreso el 1 de octubre al 31 de diciembre: 90 días.
    assert_eq!(dias(fecha(2026, 10, 1), fecha(2026, 12, 31)), 90);
    // Del 1 de enero al 15 de octubre: 285 días.
    assert_eq!(dias(fecha(2026, 1, 1), fecha(2026, 10, 15)), 285);
    // Del 1 de enero al 10 de junio: 160 días.
    assert_eq!(dias(fecha(2026, 1, 1), fecha(2026, 6, 10)), 160);
}

#[test]
fn plazos_en_dias_comerciales() {
    // 1 de julio más 90 días termina el 30 de septiembre.
    assert_eq!(sumar(fecha(2026, 7, 1), 90).unwrap(), fecha(2026, 9, 30));
    // Un término fijo de 90 días desde el 1 de marzo vence el 30 de mayo.
    assert_eq!(sumar(fecha(2026, 3, 1), 90).unwrap(), fecha(2026, 5, 30));
    // Lo que empieza un 31 cuenta desde el día siguiente.
    assert_eq!(sumar(fecha(2026, 5, 31), 90).unwrap(), fecha(2026, 8, 30));
    // Si el plazo cae al final de febrero, termina su último día.
    assert_eq!(sumar(fecha(2026, 12, 1), 90).unwrap(), fecha(2027, 2, 28));
    assert_eq!(sumar(fecha(2027, 12, 1), 90).unwrap(), fecha(2028, 2, 29));
    assert!(sumar(fecha(2026, 1, 1), 0).is_err());
}

#[test]
fn una_fecha_con_hora_no_es_una_fecha_del_contrato() {
    // Un proceso que corrió el día 20 a las 10:00 no es una fecha de retiro.
    assert!("2026-01-20T10:00".parse::<Fecha>().is_err());
    assert!("2026-01-20 10:00".parse::<Fecha>().is_err());
    assert_eq!("2026-01-20".parse::<Fecha>().unwrap(), fecha(2026, 1, 20));
    assert!("2026-02-30".parse::<Fecha>().is_err());
    assert!("20/01/2026".parse::<Fecha>().is_err());
}
