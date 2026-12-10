//! Días festivos de Colombia.
//!
//! La Ley 51 de 1983 fija los días de fiesta y traslada siete de ellos, y los
//! tres que dependen de la Pascua y caen en jueves o viernes, al lunes
//! siguiente cuando no caen en lunes. Jueves y Viernes Santo dependen de la
//! Pascua y no se trasladan. Las reglas rigen desde 1984. Ver
//! `docs/reglas/festivos.md`.

use crate::fecha::DiaSemana;
use crate::{fecha, Fecha};

/// Un día de fiesta con su nombre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Festivo {
    pub fecha: Fecha,
    pub nombre: &'static str,
}

/// Domingo de Pascua del año, por el calendario gregoriano (algoritmo de
/// Meeus, Jones y Butcher).
pub fn pascua(anio: i32) -> Fecha {
    let a = anio % 19;
    let b = anio / 100;
    let c = anio % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mes = (h + l - 7 * m + 114) / 31;
    let dia = (h + l - 7 * m + 114) % 31 + 1;
    fecha(anio, mes as u32, dia as u32)
}

fn al_lunes(f: Fecha) -> Fecha {
    let mut d = f;
    while d.dia_semana() != DiaSemana::Lunes {
        d = d.siguiente();
    }
    d
}

/// Festivos del año en orden de fecha.
///
/// Si dos festivos caen el mismo día aparecen los dos; el día es uno solo.
/// Pasó en 2025: San Pedro y San Pablo y el Sagrado Corazón cayeron el
/// lunes 30 de junio.
///
/// ```
/// use motor_nomina_co::{fecha, festivos};
///
/// let f = festivos::del_anio(2026);
/// assert!(f.iter().any(|x| x.fecha == fecha(2026, 1, 12) && x.nombre == "Reyes Magos"));
/// ```
pub fn del_anio(anio: i32) -> Vec<Festivo> {
    let p = pascua(anio);
    let fijo = |mes, dia, nombre| Festivo {
        fecha: fecha(anio, mes, dia),
        nombre,
    };
    let lunes = |mes, dia, nombre| Festivo {
        fecha: al_lunes(fecha(anio, mes, dia)),
        nombre,
    };
    let pascual = |dias: i64, nombre| Festivo {
        fecha: p.mas_dias(dias),
        nombre,
    };
    let pascual_lunes = |dias: i64, nombre| Festivo {
        fecha: al_lunes(p.mas_dias(dias)),
        nombre,
    };

    let mut lista = vec![
        fijo(1, 1, "Año Nuevo"),
        lunes(1, 6, "Reyes Magos"),
        lunes(3, 19, "San José"),
        pascual(-3, "Jueves Santo"),
        pascual(-2, "Viernes Santo"),
        fijo(5, 1, "Día del Trabajo"),
        pascual_lunes(39, "Ascensión del Señor"),
        pascual_lunes(60, "Corpus Christi"),
        pascual_lunes(68, "Sagrado Corazón"),
        lunes(6, 29, "San Pedro y San Pablo"),
        fijo(7, 20, "Independencia"),
        fijo(8, 7, "Batalla de Boyacá"),
        lunes(8, 15, "Asunción de la Virgen"),
        lunes(10, 12, "12 de octubre"),
        lunes(11, 1, "Todos los Santos"),
        lunes(11, 11, "Independencia de Cartagena"),
        fijo(12, 8, "Inmaculada Concepción"),
        fijo(12, 25, "Navidad"),
    ];
    lista.sort_by_key(|f| f.fecha);
    lista
}

/// Festivos entre dos fechas, ambas incluidas.
pub fn entre(desde: Fecha, hasta: Fecha) -> Vec<Festivo> {
    (desde.anio()..=hasta.anio())
        .flat_map(del_anio)
        .filter(|f| f.fecha >= desde && f.fecha <= hasta)
        .collect()
}

pub fn es_festivo(dia: Fecha) -> bool {
    del_anio(dia.anio()).iter().any(|f| f.fecha == dia)
}
