//! Motor de nómina colombiana: el contrato como una línea de tiempo.

pub mod calendario;
mod contrato;
mod dinero;
mod error;
mod fecha;
pub mod festivos;
pub mod vigencias;

pub use contrato::{
    vigencia_ley_2466, Contrato, Duracion, Estado, Evento, Modalidad, MotivoRetiro, Razon, Salario,
    Situacion, Vencimiento, ANTICIPACION_AVISO,
};
pub use dinero::Pesos;
pub use error::Error;
pub use fecha::{fecha, DiaSemana, Fecha};
pub use vigencias::Vigencias;

/// Pesos enteros escritos en el código: `pesos(2_000_000)`.
pub const fn pesos(valor: i64) -> Pesos {
    Pesos::new(valor)
}

/// Lo necesario para usar la librería con un solo `use`.
pub mod prelude {
    pub use crate::{
        fecha, pesos, Contrato, Duracion, Error, Estado, Evento, Fecha, Modalidad, MotivoRetiro, Pesos,
        Situacion, Vencimiento, Vigencias,
    };
}
