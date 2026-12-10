//! Motor de nómina colombiana: el contrato como una línea de tiempo.

pub mod calendario;
mod dinero;
mod error;
mod fecha;
pub mod festivos;
pub mod vigencias;

pub use dinero::Pesos;
pub use error::Error;
pub use fecha::{fecha, DiaSemana, Fecha};
pub use vigencias::Vigencias;

/// Pesos enteros escritos en el código: `pesos(2_000_000)`.
pub const fn pesos(valor: i64) -> Pesos {
    Pesos::new(valor)
}
