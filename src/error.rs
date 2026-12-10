use std::fmt;

use crate::{Fecha, Pesos};

/// Lo que puede salir mal. Cada error de la ley dice qué norma se incumple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// La fecha no existe en el calendario o no tiene el formato `AAAA-MM-DD`.
    FechaInvalida(String),
    /// Un plazo o un periodo que no tiene sentido, como uno de cero días.
    PlazoInvalido(String),
    /// No hay un valor legal vigente en esa fecha.
    SinVigencia { concepto: &'static str, fecha: Fecha },
    /// Un valor que se fija cada año por decreto no tiene el de ese año.
    FaltaDecreto {
        concepto: &'static str,
        anio: i32,
        anterior: Fecha,
    },
    /// El archivo de valores legales tiene una línea mal formada.
    ArchivoVigencias { linea: usize, motivo: String },
    /// Un evento no se puede registrar en el contrato.
    EventoInvalido(String),
    /// El salario de jornada completa es menor que el mínimo.
    SalarioBajoMinimo {
        desde: Fecha,
        salario: Pesos,
        minimo: Pesos,
        fuente: String,
    },
    /// El salario integral es menor que 13 salarios mínimos.
    IntegralBajoMinimo {
        desde: Fecha,
        salario: Pesos,
        minimo: Pesos,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::FechaInvalida(texto) => {
                write!(f, "fecha inválida: {texto} (se espera AAAA-MM-DD, sin hora)")
            }
            Error::PlazoInvalido(motivo) => write!(f, "plazo inválido: {motivo}"),
            Error::SinVigencia { concepto, fecha } => {
                write!(f, "no hay {concepto} vigente el {fecha}")
            }
            Error::FaltaDecreto {
                concepto,
                anio,
                anterior,
            } => write!(
                f,
                "falta el {concepto} de {anio}: se fija cada año por decreto y el último registrado \
                 rige desde el {anterior}; agrégalo a los valores legales"
            ),
            Error::ArchivoVigencias { linea, motivo } => {
                write!(f, "archivo de valores legales, línea {linea}: {motivo}")
            }
            Error::EventoInvalido(motivo) => write!(f, "{motivo}"),
            Error::SalarioBajoMinimo {
                desde,
                salario,
                minimo,
                fuente,
            } => write!(
                f,
                "desde el {desde} el salario {salario} es menor que el mínimo {minimo} ({fuente}; \
                 CST arts. 145 y 147): registra un otrosí o usa el salario mínimo"
            ),
            Error::IntegralBajoMinimo {
                desde,
                salario,
                minimo,
            } => write!(
                f,
                "desde el {desde} el salario integral {salario} es menor que 13 salarios \
                 mínimos, {minimo} (CST art. 132)"
            ),
        }
    }
}

impl std::error::Error for Error {}
