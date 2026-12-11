//! Periodos de nómina y sus tramos.
//!
//! Un tramo es un pedazo del periodo en el que nada cambia: el mismo salario
//! y los mismos valores legales. Si a mitad de quincena hay un otrosí, cambia
//! la jornada o sube el recargo dominical, la quincena se parte, y cada día
//! se paga con lo que regía ese día. Ver `docs/reglas/tramos.md`.

use std::collections::BTreeSet;

use crate::contrato::Salario;
use crate::festivos::{self, Festivo};
use crate::vigencias::{Hora, Vigente};
use crate::{calendario, fecha, Contrato, Error, Fecha, Pesos, Vigencias};

/// Un periodo de nómina: de una fecha a otra, ambas incluidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periodo {
    pub desde: Fecha,
    pub hasta: Fecha,
}

impl Periodo {
    pub fn new(desde: Fecha, hasta: Fecha) -> Result<Periodo, Error> {
        if hasta < desde {
            return Err(Error::PlazoInvalido(format!(
                "el periodo termina ({hasta}) antes de empezar ({desde})"
            )));
        }
        Ok(Periodo { desde, hasta })
    }

    /// El mes completo.
    ///
    /// # Panics
    ///
    /// Si el mes no existe.
    pub fn mes(anio: i32, mes: u32) -> Periodo {
        let desde = fecha(anio, mes, 1);
        Periodo {
            desde,
            hasta: desde.fin_de_mes(),
        }
    }

    /// Días comerciales del periodo.
    pub fn dias(&self) -> u32 {
        calendario::dias(self.desde, self.hasta)
    }
}

/// Las dos quincenas de un mes.
pub struct Quincena;

impl Quincena {
    /// Del 1 al 15.
    ///
    /// # Panics
    ///
    /// Si el mes no existe.
    pub fn primera(anio: i32, mes: u32) -> Periodo {
        Periodo {
            desde: fecha(anio, mes, 1),
            hasta: fecha(anio, mes, 15),
        }
    }

    /// Del 16 al último día del mes. Siempre vale 15 días comerciales.
    ///
    /// # Panics
    ///
    /// Si el mes no existe.
    pub fn segunda(anio: i32, mes: u32) -> Periodo {
        let desde = fecha(anio, mes, 16);
        Periodo {
            desde,
            hasta: desde.fin_de_mes(),
        }
    }
}

/// Un pedazo del periodo en el que el salario y los valores legales no cambian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tramo {
    pub desde: Fecha,
    pub hasta: Fecha,
    /// Días comerciales del tramo.
    pub dias: u32,
    /// Salario mensual que rige en el tramo.
    pub salario: Pesos,
    pub salario_minimo: Vigente<Pesos>,
    pub auxilio_transporte: Vigente<Pesos>,
    pub jornada_semanal: Vigente<u32>,
    pub recargo_dominical: Vigente<u32>,
    pub inicio_noche: Vigente<Hora>,
    pub domingos: Vec<Fecha>,
    pub festivos: Vec<Festivo>,
    /// Si el empleador da el transporte en el tramo.
    pub transporte_del_empleador: bool,
    /// Por qué empieza el tramo.
    pub causas: Vec<String>,
}

impl Tramo {
    /// Horas al mes con las que se divide el salario para hallar el valor de
    /// la hora ordinaria: la jornada semanal ÷ 6 días × 30 días.
    ///
    /// La ley fija la jornada semanal (CST art. 161), no el divisor; esta es
    /// la convención con la que se paga en Colombia: 240 con 48 horas, 220 con
    /// 44 y 210 con 42.
    pub fn divisor_hora(&self) -> u32 {
        self.jornada_semanal.valor * 30 / 6
    }
}

impl Contrato {
    /// Parte el periodo en tramos, solo en los días en que el contrato rige.
    ///
    /// Devuelve un error si en algún tramo el salario queda por debajo del
    /// mínimo, o el integral por debajo de 13 mínimos.
    pub fn tramos(&self, periodo: Periodo, vigencias: &Vigencias) -> Result<Vec<Tramo>, Error> {
        let estado_inicial = self.estado_al(self.inicio());
        if estado_inicial.situacion == crate::Situacion::Anulado {
            return Ok(Vec::new());
        }
        let desde = periodo.desde.max(self.inicio());
        let hasta = match self.ultimo_dia() {
            Some(u) => periodo.hasta.min(u),
            None => periodo.hasta,
        };
        if hasta < desde {
            return Ok(Vec::new());
        }

        let mut cortes: BTreeSet<Fecha> = BTreeSet::new();
        cortes.insert(desde);
        for c in vigencias.cambios(desde, hasta) {
            cortes.insert(c.fecha);
        }
        // El mínimo y el auxilio son de cada año: un periodo que cruza el 1 de
        // enero se parte ahí aunque falte el decreto, para no pagar enero con
        // los valores de diciembre.
        for anio in desde.anio() + 1..=hasta.anio() {
            cortes.insert(fecha(anio, 1, 1));
        }
        for (f, _) in self.otrosies() {
            if f > desde && f <= hasta {
                cortes.insert(f);
            }
        }
        for (f, _) in self.cambios_de_transporte() {
            if f > desde && f <= hasta {
                cortes.insert(f);
            }
        }
        let cortes: Vec<Fecha> = cortes.into_iter().collect();

        let mut tramos = Vec::with_capacity(cortes.len());
        for (i, inicio) in cortes.iter().copied().enumerate() {
            let fin = cortes.get(i + 1).map(|s| s.anterior()).unwrap_or(hasta);
            let minimo = vigencias.salario_minimo(inicio)?;
            let salario = match self.salario_pactado(inicio) {
                Salario::Fijo(s) => s,
                Salario::Minimo => minimo.valor,
            };
            if self.es_integral() {
                let trece = minimo.valor.veces(13);
                if salario < trece {
                    return Err(Error::IntegralBajoMinimo {
                        desde: inicio,
                        salario,
                        minimo: trece,
                    });
                }
            } else if salario < minimo.valor {
                return Err(Error::SalarioBajoMinimo {
                    desde: inicio,
                    salario,
                    minimo: minimo.valor,
                    fuente: minimo.fuente.clone(),
                });
            }

            let mut causas = Vec::new();
            if i == 0 {
                causas.push(if inicio == self.inicio() {
                    "inicio del contrato".to_string()
                } else {
                    "inicio del periodo".to_string()
                });
            }
            for (f, s) in self.otrosies() {
                if f == inicio {
                    causas.push(format!("otrosí: salario {s}"));
                }
            }
            for (f, da) in self.cambios_de_transporte() {
                if f == inicio && i > 0 {
                    causas.push(if da {
                        "el empleador empieza a dar el transporte".to_string()
                    } else {
                        "el empleador deja de dar el transporte".to_string()
                    });
                }
            }
            for c in vigencias.cambios_del_dia(inicio) {
                causas.push(format!("{}: {} ({})", c.concepto.nombre(), c.valor, c.fuente));
            }

            let mut domingos = Vec::new();
            let mut d = inicio;
            while d <= fin {
                if d.es_domingo() {
                    domingos.push(d);
                }
                d = d.siguiente();
            }

            tramos.push(Tramo {
                desde: inicio,
                hasta: fin,
                dias: calendario::dias(inicio, fin),
                salario,
                salario_minimo: minimo,
                auxilio_transporte: vigencias.auxilio_transporte(inicio)?,
                jornada_semanal: vigencias.jornada_semanal(inicio)?,
                recargo_dominical: vigencias.recargo_dominical(inicio)?,
                inicio_noche: vigencias.inicio_noche(inicio)?,
                domingos,
                festivos: festivos::entre(inicio, fin),
                transporte_del_empleador: self.transporte_del_empleador(inicio),
                causas,
            });
        }
        Ok(tramos)
    }
}
