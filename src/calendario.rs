//! Calendario comercial de nómina: meses de 30 días y años de 360.
//!
//! Es la única forma en que la librería cuenta días de nómina, para que
//! nunca haya dos maneras de contar el mismo periodo.
//!
//! - Todo mes pesa 30 días. El 31 pesa 0: no suma ni descuenta días.
//! - El último día de febrero completa el mes hasta 30: el 28 pesa 3 en un
//!   año común y el 29 pesa 2 en un año bisiesto.
//! - Lo que empieza un 31 cuenta desde el día siguiente.
//!
//! El año de 360 días es la base con la que el Código Sustantivo del Trabajo
//! proporciona las prestaciones (arts. 249 y 306). El mes de 30 días para el
//! salario es la convención de la nómina colombiana. Ver
//! `docs/reglas/calendario.md`.

use crate::fecha::dias_del_mes;
use crate::{Error, Fecha};

// Cada día ocupa un rango de "casillas" comerciales: el mes tiene las casillas
// 1 a 30. Un día normal ocupa la suya; el 31 no ocupa ninguna; el último día
// de febrero ocupa desde la suya hasta la 30.
fn base(f: Fecha) -> i64 {
    f.anio() as i64 * 360 + (f.mes() as i64 - 1) * 30
}

fn primera_casilla(f: Fecha) -> i64 {
    // Un 31 empieza en la casilla 31, que es la primera del mes siguiente.
    base(f) + f.dia() as i64
}

fn ultima_casilla(f: Fecha) -> i64 {
    if f.dia() == 31 || (f.mes() == 2 && f.es_fin_de_mes()) {
        base(f) + 30
    } else {
        base(f) + f.dia() as i64
    }
}

fn fecha_de_casilla(c: i64) -> Fecha {
    let c0 = c - 1;
    let anio = c0.div_euclid(360) as i32;
    let resto = c0.rem_euclid(360);
    let mes = (resto / 30 + 1) as u32;
    let dia = (resto % 30 + 1) as u32;
    Fecha::new(anio, mes, dia.min(dias_del_mes(anio, mes)))
        .expect("la casilla siempre cae en un día del calendario")
}

/// Días comerciales entre dos fechas, ambas incluidas. Cero si `hasta` es
/// anterior a `desde` o si el rango solo tiene días 31.
///
/// ```
/// use motor_nomina_co::{calendario, fecha};
///
/// // Del 31 de octubre al 5 de noviembre: el 31 no cuenta.
/// assert_eq!(calendario::dias(fecha(2026, 10, 31), fecha(2026, 11, 5)), 5);
/// // La segunda quincena de febrero tiene 15 días aunque el mes tenga 28.
/// assert_eq!(calendario::dias(fecha(2026, 2, 16), fecha(2026, 2, 28)), 15);
/// ```
pub fn dias(desde: Fecha, hasta: Fecha) -> u32 {
    (ultima_casilla(hasta) - primera_casilla(desde) + 1).max(0) as u32
}

/// Cuántos días comerciales vale un día del calendario: 0, 1, 2 o 3.
pub fn peso(dia: Fecha) -> u32 {
    dias(dia, dia)
}

/// Último día de un plazo de `n` días comerciales que empieza en `desde`.
///
/// Si el plazo termina en la casilla 30 de un mes de 31 días, termina el 30;
/// si termina en febrero más allá de su último día, termina el último día de
/// febrero.
///
/// ```
/// use motor_nomina_co::{calendario, fecha};
///
/// assert_eq!(calendario::sumar(fecha(2026, 7, 1), 90)?, fecha(2026, 9, 30));
/// # Ok::<(), motor_nomina_co::Error>(())
/// ```
pub fn sumar(desde: Fecha, n: u32) -> Result<Fecha, Error> {
    if n == 0 {
        return Err(Error::PlazoInvalido("un plazo debe tener al menos un día".into()));
    }
    Ok(fecha_de_casilla(primera_casilla(desde) + n as i64 - 1))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::fecha;

    #[test]
    fn el_peso_de_cada_dia_suma_30_por_mes() {
        for anio in [2026, 2028] {
            for mes in 1..=12 {
                let total: u32 = (1..=dias_del_mes(anio, mes))
                    .map(|d| peso(fecha(anio, mes, d)))
                    .sum();
                assert_eq!(total, 30, "{anio}-{mes}");
            }
        }
    }

    #[test]
    fn sumar_da_el_primer_dia_que_completa_el_plazo() {
        let mut f = fecha(2026, 1, 1);
        while f < fecha(2029, 1, 1) {
            for n in [1, 15, 30, 90, 360] {
                let fin = sumar(f, n).unwrap();
                assert!(dias(f, fin) >= n, "{f} + {n} = {fin}");
                assert!(dias(f, fin.anterior()) < n, "{f} + {n} = {fin}");
                // Solo el último día de febrero puede pasarse: pesa más de 1.
                if dias(f, fin) != n {
                    assert!(fin.mes() == 2 && fin.es_fin_de_mes(), "{f} + {n} = {fin}");
                }
            }
            f = f.siguiente();
        }
    }
}
