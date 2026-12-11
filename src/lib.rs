//! Motor de nómina colombiana: el contrato como una línea de tiempo.
//!
//! Recibe la historia de un contrato (cómo se pactó y los eventos que le
//! pasaron) y responde qué dice la ley en cada fecha: si está vigente, si se renovó,
//! cuándo termina, y en qué tramos se parte un periodo de nómina porque
//! cambió el salario o un valor legal. Cada dato trae la norma que lo
//! respalda.
//!
//! ```
//! use motor_nomina_co::prelude::*;
//!
//! // Término fijo de 90 días con un otrosí.
//! let mut contrato = Contrato::termino_fijo(fecha(2026, 3, 1), Duracion::dias(90))
//!     .con_salario(pesos(2_000_000));
//! contrato.registrar(Evento::Otrosi { desde: fecha(2026, 7, 10), salario: pesos(2_400_000) })?;
//!
//! // Vencía el 30 de mayo y la ley lo renovó por otros 90 días.
//! let estado = contrato.estado_al(fecha(2026, 7, 20));
//! assert_eq!(estado.situacion, Situacion::Vigente);
//! assert_eq!(estado.prorrogas, 1);
//! assert_eq!(estado.fin_previsto, Some(fecha(2026, 8, 30)));
//!
//! // Faltan menos de 45 días para el vencimiento: hay que decidir si se
//! // renueva. Para no renovarlo, la notificación va a más tardar el 31 de julio.
//! assert!(matches!(estado.vencimiento, Some(Vencimiento::PorDecidir { faltan: 11, .. })));
//! assert_eq!(estado.alertas.len(), 1);
//!
//! // La primera quincena de julio de 2026 tiene tres tramos: el otrosí del
//! // 10 y la jornada de 42 horas desde el 15.
//! let tramos = contrato.tramos(Quincena::primera(2026, 7), Vigencias::oficiales())?;
//! assert_eq!(tramos.len(), 3);
//! assert_eq!(tramos[1].salario, pesos(2_400_000));
//! assert_eq!(tramos[2].divisor_hora(), 210);
//! # Ok::<(), motor_nomina_co::Error>(())
//! ```

pub mod calendario;
mod contrato;
mod devengos;
mod dinero;
mod error;
mod fecha;
pub mod festivos;
mod tramos;
pub mod vigencias;

pub use contrato::{
    vigencia_ley_2466, Contrato, Duracion, Estado, Evento, Modalidad, MotivoRetiro, Razon, Salario,
    Situacion, Vencimiento, ANTICIPACION_NOTIFICACION,
};
pub use devengos::{Concepto, Devengos, Linea, Redondeo, SinAuxilio};
pub use dinero::Pesos;
pub use error::Error;
pub use fecha::{fecha, DiaSemana, Fecha};
pub use tramos::{Periodo, Quincena, Tramo};
pub use vigencias::Vigencias;

/// Pesos enteros escritos en el código: `pesos(2_000_000)`.
pub const fn pesos(valor: i64) -> Pesos {
    Pesos::new(valor)
}

/// Lo necesario para usar la librería con un solo `use`.
pub mod prelude {
    pub use crate::{
        fecha, pesos, Concepto, Contrato, Devengos, Duracion, Error, Estado, Evento, Fecha, Modalidad,
        MotivoRetiro, Periodo, Pesos, Quincena, Redondeo, Situacion, Tramo, Vencimiento, Vigencias,
    };
}
