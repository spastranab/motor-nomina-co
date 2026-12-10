use std::fmt;
use std::str::FromStr;

use crate::Error;

/// Fecha del calendario, sin hora.
///
/// En nómina una fecha nunca lleva hora: el retiro, el inicio o un otrosí
/// ocurren en un día. Una marca de tiempo como `2026-01-20T10:00` es un dato
/// del proceso que la registró, no una fecha del contrato, y aquí se rechaza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fecha {
    anio: i32,
    mes: u32,
    dia: u32,
}

/// Día de la semana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiaSemana {
    Lunes,
    Martes,
    Miercoles,
    Jueves,
    Viernes,
    Sabado,
    Domingo,
}

const MESES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

impl Fecha {
    /// Crea una fecha y verifica que exista en el calendario.
    pub fn new(anio: i32, mes: u32, dia: u32) -> Result<Fecha, Error> {
        if !(1..=9999).contains(&anio)
            || !(1..=12).contains(&mes)
            || dia == 0
            || dia > dias_del_mes(anio, mes)
        {
            return Err(Error::FechaInvalida(format!("{anio:04}-{mes:02}-{dia:02}")));
        }
        Ok(Fecha { anio, mes, dia })
    }

    pub fn anio(&self) -> i32 {
        self.anio
    }

    pub fn mes(&self) -> u32 {
        self.mes
    }

    pub fn dia(&self) -> u32 {
        self.dia
    }

    /// Último día del mes de esta fecha.
    pub fn fin_de_mes(&self) -> Fecha {
        Fecha {
            dia: dias_del_mes(self.anio, self.mes),
            ..*self
        }
    }

    pub fn es_fin_de_mes(&self) -> bool {
        self.dia == dias_del_mes(self.anio, self.mes)
    }

    pub fn dia_semana(&self) -> DiaSemana {
        // El 1 de enero de 1970 fue jueves.
        match (ordinal(*self) + 3).rem_euclid(7) {
            0 => DiaSemana::Lunes,
            1 => DiaSemana::Martes,
            2 => DiaSemana::Miercoles,
            3 => DiaSemana::Jueves,
            4 => DiaSemana::Viernes,
            5 => DiaSemana::Sabado,
            _ => DiaSemana::Domingo,
        }
    }

    pub fn es_domingo(&self) -> bool {
        self.dia_semana() == DiaSemana::Domingo
    }

    /// Suma (o resta, si es negativo) días del calendario.
    pub fn mas_dias(&self, dias: i64) -> Fecha {
        desde_ordinal(ordinal(*self) + dias)
    }

    pub fn siguiente(&self) -> Fecha {
        self.mas_dias(1)
    }

    pub fn anterior(&self) -> Fecha {
        self.mas_dias(-1)
    }

    /// Días del calendario desde `self` hasta `otra` (negativo si `otra` es anterior).
    pub fn dias_calendario_hasta(&self, otra: Fecha) -> i64 {
        ordinal(otra) - ordinal(*self)
    }

    /// La misma fecha `n` años después. Un 29 de febrero pasa al 28 si el año
    /// de llegada no es bisiesto.
    pub fn mas_anios(&self, n: i32) -> Fecha {
        self.mas_meses(n * 12)
    }

    /// El mismo día `n` meses después. Si ese día no existe en el mes de
    /// llegada, el último día de ese mes: 31 de enero más un mes es 28 de febrero.
    pub fn mas_meses(&self, n: i32) -> Fecha {
        let total = self.anio * 12 + self.mes as i32 - 1 + n;
        let anio = total.div_euclid(12);
        let mes = total.rem_euclid(12) as u32 + 1;
        let dia = self.dia.min(dias_del_mes(anio, mes));
        Fecha { anio, mes, dia }
    }

    /// Formato corto en español: `30-may-2026`.
    pub fn corta(&self) -> String {
        format!("{}-{}-{}", self.dia, MESES[self.mes as usize - 1], self.anio)
    }
}

/// Crea una fecha a partir de valores escritos en el código.
///
/// Pensada para ejemplos y pruebas. Con datos que vienen de afuera usa
/// [`Fecha::new`] o `"AAAA-MM-DD".parse()`, que devuelven un error.
///
/// # Panics
///
/// Si la fecha no existe en el calendario.
pub fn fecha(anio: i32, mes: u32, dia: u32) -> Fecha {
    match Fecha::new(anio, mes, dia) {
        Ok(f) => f,
        Err(e) => panic!("{e}"),
    }
}

pub(crate) fn es_bisiesto(anio: i32) -> bool {
    (anio % 4 == 0 && anio % 100 != 0) || anio % 400 == 0
}

pub(crate) fn dias_del_mes(anio: i32, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if es_bisiesto(anio) => 29,
        2 => 28,
        _ => 0,
    }
}

// Días desde el 1 de enero de 1970 (algoritmo de Howard Hinnant).
fn ordinal(f: Fecha) -> i64 {
    let (m, d) = (f.mes as i64, f.dia as i64);
    let y = if m <= 2 { f.anio as i64 - 1 } else { f.anio as i64 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn desde_ordinal(z: i64) -> Fecha {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let anio = (yoe + era * 400 + if mes <= 2 { 1 } else { 0 }) as i32;
    Fecha { anio, mes, dia }
}

impl FromStr for Fecha {
    type Err = Error;

    /// Lee fechas en formato `AAAA-MM-DD`. Rechaza cualquier otra forma,
    /// incluida una fecha con hora.
    fn from_str(texto: &str) -> Result<Fecha, Error> {
        let invalida = || Error::FechaInvalida(texto.to_string());
        let t = texto.trim();
        let b = t.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(invalida());
        }
        let numero = |r: std::ops::Range<usize>| -> Result<u32, Error> {
            let parte = &t[r];
            if !parte.bytes().all(|c| c.is_ascii_digit()) {
                return Err(invalida());
            }
            parte.parse().map_err(|_| invalida())
        };
        Fecha::new(numero(0..4)? as i32, numero(5..7)?, numero(8..10)?)
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.anio, self.mes, self.dia)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valida_el_calendario() {
        assert!(Fecha::new(2024, 2, 29).is_ok());
        assert!(Fecha::new(2026, 2, 29).is_err());
        assert!(Fecha::new(2026, 13, 1).is_err());
        assert!(Fecha::new(2026, 4, 31).is_err());
    }

    #[test]
    fn ida_y_vuelta_por_el_ordinal() {
        let mut f = fecha(2023, 1, 1);
        for _ in 0..2_000 {
            let s = f.siguiente();
            assert_eq!(s.anterior(), f);
            assert_eq!(f.dias_calendario_hasta(s), 1);
            f = s;
        }
        assert_eq!(fecha(2026, 12, 31).siguiente(), fecha(2027, 1, 1));
        assert_eq!(fecha(2028, 2, 28).siguiente(), fecha(2028, 2, 29));
    }

    #[test]
    fn dia_de_la_semana() {
        assert_eq!(fecha(1970, 1, 1).dia_semana(), DiaSemana::Jueves);
        assert_eq!(fecha(2026, 7, 1).dia_semana(), DiaSemana::Miercoles);
        assert!(fecha(2026, 7, 5).es_domingo());
    }

    #[test]
    fn formato_corto() {
        assert_eq!(fecha(2026, 5, 30).corta(), "30-may-2026");
    }
}
