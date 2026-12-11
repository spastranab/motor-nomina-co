//! Lo que se gana en un periodo, tramo por tramo.
//!
//! No liquida el contrato: dice cuánto se gana en el periodo por cada
//! concepto, con una línea por concepto y tramo. Cada línea trae sus días, la
//! base mensual, el valor y la norma. Ver `docs/reglas/sueldo.md` y
//! `docs/reglas/auxilio-transporte.md`.

use std::fmt;

use crate::{Contrato, Error, Fecha, Periodo, Pesos, Tramo, Vigencias};

const MES_DE_30: &str = "mes de 30 días; Resolución 2388 de 2016 (PILA)";
const DIAS_TRABAJADOS: &str = "Ley 15 de 1959, art. 2, parágrafo";
const INTEGRAL: &str = "CST art. 132, numeral 2";
const TRANSPORTE_DEL_EMPLEADOR: &str = "Ley 15 de 1959, art. 4";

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
    /// El auxilio de transporte por los días del tramo, si hay derecho.
    AuxilioTransporte,
}

impl fmt::Display for Concepto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Concepto::Sueldo => "sueldo",
            Concepto::AuxilioTransporte => "auxilio de transporte",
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

/// Un tramo sin auxilio de transporte, con el porqué.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SinAuxilio {
    pub desde: Fecha,
    pub hasta: Fecha,
    pub motivo: String,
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
    /// Los tramos sin auxilio de transporte y por qué.
    pub sin_auxilio: Vec<SinAuxilio>,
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
    /// Sueldo de cada tramo = salario mensual ÷ 30 × días comerciales.
    /// Auxilio de transporte = valor del año ÷ 30 × días, si el salario es de
    /// hasta 2 mínimos, no es integral y el empleador no da el transporte. Todos los días del tramo cuentan como
    /// trabajados: las ausencias todavía no están.
    pub fn devengos(
        &self,
        periodo: Periodo,
        vigencias: &Vigencias,
        redondeo: Redondeo,
    ) -> Result<Devengos, Error> {
        let tramos = self.tramos(periodo, vigencias)?;
        let mut lineas = Vec::with_capacity(tramos.len() * 2);
        let mut sin_auxilio = Vec::new();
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
            match self.sin_derecho_al_auxilio(t) {
                None => {
                    let auxilio = &t.auxilio_transporte;
                    lineas.push(Linea {
                        concepto: Concepto::AuxilioTransporte,
                        desde: t.desde,
                        hasta: t.hasta,
                        dias: t.dias,
                        base: auxilio.valor,
                        valor: redondeo.aplicar(auxilio.valor.proporcion(t.dias as i64, 30)),
                        norma: format!("{}; solo días trabajados: {DIAS_TRABAJADOS}", auxilio.fuente),
                    });
                }
                Some((motivo, norma)) => sin_auxilio.push(SinAuxilio {
                    desde: t.desde,
                    hasta: t.hasta,
                    motivo,
                    norma,
                }),
            }
        }
        Ok(Devengos {
            periodo,
            redondeo,
            tramos,
            lineas,
            sin_auxilio,
        })
    }

    /// Por qué un tramo no tiene auxilio de transporte, o `None` si lo tiene.
    fn sin_derecho_al_auxilio(&self, t: &Tramo) -> Option<(String, String)> {
        if self.es_integral() {
            return Some((
                "el salario integral ya compensa los subsidios".to_string(),
                INTEGRAL.to_string(),
            ));
        }
        if t.transporte_del_empleador {
            return Some((
                "el empleador da el transporte".to_string(),
                TRANSPORTE_DEL_EMPLEADOR.to_string(),
            ));
        }
        let tope = t.salario_minimo.valor.veces(2);
        if t.salario > tope {
            return Some((
                format!("el salario {} pasa de 2 salarios mínimos ({tope})", t.salario),
                format!("{}: hasta 2 salarios mínimos", t.auxilio_transporte.fuente),
            ));
        }
        None
    }
}
