//! Lo que se gana en un periodo, tramo por tramo.
//!
//! No liquida el contrato: dice cuánto se gana en el periodo por cada
//! concepto, con una línea por concepto y tramo. Cada línea trae sus días, la
//! base mensual, el valor y la norma. Ver `docs/reglas/sueldo.md`.

use std::fmt;

use crate::{Contrato, Error, Fecha, Periodo, Pesos, Tramo, Vigencias};

const MES_DE_30: &str = "mes de 30 días; Resolución 2388 de 2016 (PILA)";

/// Cómo se redondea cada línea. La ley no fija redondeo para el sueldo ni
/// para el auxilio de transporte: lo decide quien usa la librería, y no hay
/// uno por defecto. El redondeo de los aportes sí es ley y llega con ellos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Redondeo {
    /// Cada línea exacta, hasta el centavo (la mitad del centavo hacia arriba).
    SinRedondeo,
    /// Cada línea al peso más cercano (la mitad hacia arriba).
    AlPeso,
}

impl Redondeo {
    fn aplicar(self, valor: Pesos) -> Pesos {
        match self {
            Redondeo::SinRedondeo => valor,
            Redondeo::AlPeso => valor.al_peso(),
        }
    }
}

/// Qué se paga en una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Concepto {
    /// El salario por los días del tramo.
    Sueldo,
}

impl fmt::Display for Concepto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Concepto::Sueldo => "sueldo",
        })
    }
}

/// Un concepto en un tramo: base mensual ÷ 30 × días.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linea {
    pub concepto: Concepto,
    pub desde: Fecha,
    pub hasta: Fecha,
    /// Días comerciales del tramo.
    pub dias: u32,
    /// El valor mensual del que sale la línea.
    pub base: Pesos,
    pub valor: Pesos,
    /// La norma que la respalda.
    pub norma: String,
}

/// Lo que se gana en un periodo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Devengos {
    pub periodo: Periodo,
    pub redondeo: Redondeo,
    /// Los tramos de los que salen las líneas.
    pub tramos: Vec<Tramo>,
    /// Una línea por concepto y tramo, en orden de fecha.
    pub lineas: Vec<Linea>,
}

impl Devengos {
    /// La suma de las líneas de un concepto.
    pub fn total(&self, concepto: Concepto) -> Pesos {
        self.lineas
            .iter()
            .filter(|l| l.concepto == concepto)
            .fold(Pesos::CERO, |suma, l| suma + l.valor)
    }
}

impl Contrato {
    /// Lo que se gana en el periodo, tramo por tramo.
    ///
    /// Sueldo de cada tramo = salario mensual ÷ 30 × días comerciales. Todos
    /// los días del tramo cuentan como trabajados: las ausencias todavía no
    /// están.
    pub fn devengos(
        &self,
        periodo: Periodo,
        vigencias: &Vigencias,
        redondeo: Redondeo,
    ) -> Result<Devengos, Error> {
        let tramos = self.tramos(periodo, vigencias)?;
        let mut lineas = Vec::with_capacity(tramos.len());
        for t in &tramos {
            lineas.push(Linea {
                concepto: Concepto::Sueldo,
                desde: t.desde,
                hasta: t.hasta,
                dias: t.dias,
                base: t.salario,
                valor: redondeo.aplicar(t.salario.proporcion(t.dias as i64, 30)),
                norma: MES_DE_30.to_string(),
            });
        }
        Ok(Devengos {
            periodo,
            redondeo,
            tramos,
            lineas,
        })
    }
}
