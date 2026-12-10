//! Valores legales con su fecha de vigencia.
//!
//! Cada valor se resuelve por la fecha real del día. Si un valor cambia a
//! mitad de un periodo, el periodo se parte en tramos (ver [`crate::Tramo`]).
//! Los valores oficiales viven en `parametros/legales.csv`, cada uno con su
//! norma. Ver `docs/reglas/valores-legales.md`.

use std::fmt;
use std::sync::OnceLock;

use crate::{Error, Fecha, Pesos};

const OFICIALES: &str = include_str!("../parametros/legales.csv");

/// Qué valor legal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Concepto {
    SalarioMinimo,
    AuxilioTransporte,
    JornadaSemanal,
    RecargoDominical,
    InicioNoche,
}

impl Concepto {
    pub const TODOS: [Concepto; 5] = [
        Concepto::SalarioMinimo,
        Concepto::AuxilioTransporte,
        Concepto::JornadaSemanal,
        Concepto::RecargoDominical,
        Concepto::InicioNoche,
    ];

    /// Nombre en el archivo de valores.
    pub fn clave(self) -> &'static str {
        match self {
            Concepto::SalarioMinimo => "salario_minimo",
            Concepto::AuxilioTransporte => "auxilio_transporte",
            Concepto::JornadaSemanal => "jornada_semanal",
            Concepto::RecargoDominical => "recargo_dominical",
            Concepto::InicioNoche => "inicio_noche",
        }
    }

    /// Nombre para personas.
    pub fn nombre(self) -> &'static str {
        match self {
            Concepto::SalarioMinimo => "salario mínimo",
            Concepto::AuxilioTransporte => "auxilio de transporte",
            Concepto::JornadaSemanal => "jornada máxima semanal",
            Concepto::RecargoDominical => "recargo dominical y festivo",
            Concepto::InicioNoche => "inicio del trabajo nocturno",
        }
    }

    /// Se fija cada año por decreto: cada valor rige solo en el año en que
    /// empieza. El salario mínimo se fija para cada año (Ley 278 de 1996,
    /// art. 8) y el auxilio de transporte se decreta con él.
    pub fn es_anual(self) -> bool {
        matches!(self, Concepto::SalarioMinimo | Concepto::AuxilioTransporte)
    }

    fn desde_clave(clave: &str) -> Option<Concepto> {
        Concepto::TODOS.into_iter().find(|c| c.clave() == clave)
    }
}

/// Hora del día, sin fecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hora {
    hora: u8,
    minuto: u8,
}

impl Hora {
    pub fn new(hora: u8, minuto: u8) -> Option<Hora> {
        (hora < 24 && minuto < 60).then_some(Hora { hora, minuto })
    }

    pub fn hora(&self) -> u8 {
        self.hora
    }

    pub fn minuto(&self) -> u8 {
        self.minuto
    }
}

impl fmt::Display for Hora {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hora, self.minuto)
    }
}

/// Un valor legal y de dónde sale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vigente<T> {
    pub valor: T,
    /// Desde cuándo rige.
    pub desde: Fecha,
    /// La norma que lo fija.
    pub fuente: String,
}

/// Un valor legal que empieza a regir en una fecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cambio {
    pub fecha: Fecha,
    pub concepto: Concepto,
    /// El valor nuevo, escrito para personas: `90 %`, `42 h`, `19:00`.
    pub valor: String,
    pub fuente: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Valor {
    Pesos(Pesos),
    Numero(u32),
    Hora(Hora),
}

#[derive(Debug, Clone)]
struct Linea {
    concepto: Concepto,
    desde: Fecha,
    valor: Valor,
    fuente: String,
}

/// Tabla de valores legales por fecha.
#[derive(Debug, Clone)]
pub struct Vigencias {
    // Ordenadas por concepto y fecha.
    lineas: Vec<Linea>,
}

impl Vigencias {
    /// Los valores oficiales que trae la librería.
    pub fn oficiales() -> &'static Vigencias {
        static TABLA: OnceLock<Vigencias> = OnceLock::new();
        TABLA.get_or_init(|| Vigencias::desde_csv(OFICIALES).expect("parametros/legales.csv debe ser válido"))
    }

    /// Lee una tabla con el formato de `parametros/legales.csv`:
    /// `concepto,desde,valor,fuente`, con líneas de comentario que empiezan
    /// por `#`. Sirve para pruebas con valores inventados.
    pub fn desde_csv(texto: &str) -> Result<Vigencias, Error> {
        let mut lineas = Vec::new();
        for (i, crudo) in texto.lines().enumerate() {
            let n = i + 1;
            let linea = crudo.trim();
            if linea.is_empty() || linea.starts_with('#') {
                continue;
            }
            let error = |motivo: String| Error::ArchivoVigencias { linea: n, motivo };
            let partes: Vec<&str> = linea.splitn(4, ',').map(str::trim).collect();
            if partes.len() != 4 {
                return Err(error("se esperan 4 columnas: concepto,desde,valor,fuente".into()));
            }
            let concepto = Concepto::desde_clave(partes[0])
                .ok_or_else(|| error(format!("concepto desconocido: {}", partes[0])))?;
            let desde: Fecha = partes[1].parse().map_err(|e: Error| error(e.to_string()))?;
            let valor = leer_valor(concepto, partes[2])
                .ok_or_else(|| error(format!("valor inválido para {}: {}", concepto.clave(), partes[2])))?;
            if partes[3].is_empty() {
                return Err(error("cada valor debe citar su norma".into()));
            }
            lineas.push(Linea {
                concepto,
                desde,
                valor,
                fuente: partes[3].to_string(),
            });
        }
        lineas.sort_by_key(|l| (l.concepto, l.desde));
        for par in lineas.windows(2) {
            if par[0].concepto == par[1].concepto && par[0].desde == par[1].desde {
                return Err(Error::ArchivoVigencias {
                    linea: 0,
                    motivo: format!(
                        "{} tiene dos valores desde {}",
                        par[0].concepto.clave(),
                        par[0].desde
                    ),
                });
            }
        }
        Ok(Vigencias { lineas })
    }

    fn linea(&self, concepto: Concepto, dia: Fecha) -> Result<&Linea, Error> {
        let l = self
            .lineas
            .iter()
            .rfind(|l| l.concepto == concepto && l.desde <= dia)
            .ok_or(Error::SinVigencia {
                concepto: concepto.nombre(),
                fecha: dia,
            })?;
        if concepto.es_anual() && l.desde.anio() < dia.anio() {
            return Err(Error::FaltaDecreto {
                concepto: concepto.nombre(),
                anio: dia.anio(),
                anterior: l.desde,
            });
        }
        Ok(l)
    }

    fn vigente<T>(
        &self,
        concepto: Concepto,
        dia: Fecha,
        f: impl Fn(Valor) -> T,
    ) -> Result<Vigente<T>, Error> {
        let l = self.linea(concepto, dia)?;
        Ok(Vigente {
            valor: f(l.valor),
            desde: l.desde,
            fuente: l.fuente.clone(),
        })
    }

    /// Salario mínimo mensual vigente ese día.
    pub fn salario_minimo(&self, dia: Fecha) -> Result<Vigente<Pesos>, Error> {
        self.vigente(Concepto::SalarioMinimo, dia, pesos)
    }

    /// Auxilio de transporte mensual vigente ese día.
    pub fn auxilio_transporte(&self, dia: Fecha) -> Result<Vigente<Pesos>, Error> {
        self.vigente(Concepto::AuxilioTransporte, dia, pesos)
    }

    /// Jornada máxima semanal en horas.
    pub fn jornada_semanal(&self, dia: Fecha) -> Result<Vigente<u32>, Error> {
        self.vigente(Concepto::JornadaSemanal, dia, numero)
    }

    /// Recargo por trabajar en día de descanso obligatorio, en porcentaje.
    pub fn recargo_dominical(&self, dia: Fecha) -> Result<Vigente<u32>, Error> {
        self.vigente(Concepto::RecargoDominical, dia, numero)
    }

    /// Hora en que empieza el trabajo nocturno. Termina a las 6:00 del día
    /// siguiente (CST art. 160).
    pub fn inicio_noche(&self, dia: Fecha) -> Result<Vigente<Hora>, Error> {
        self.vigente(Concepto::InicioNoche, dia, |v| match v {
            Valor::Hora(h) => h,
            _ => unreachable!("el archivo se valida al leerlo"),
        })
    }

    /// Valores que empiezan a regir después de `desde` y hasta `hasta`,
    /// incluido. Son las fechas en que un periodo se parte.
    pub fn cambios(&self, desde: Fecha, hasta: Fecha) -> Vec<Cambio> {
        let mut cambios: Vec<Cambio> = self
            .lineas
            .iter()
            .filter(|l| l.desde > desde && l.desde <= hasta)
            .map(|l| Cambio {
                fecha: l.desde,
                concepto: l.concepto,
                valor: mostrar(l),
                fuente: l.fuente.clone(),
            })
            .collect();
        cambios.sort_by_key(|c| (c.fecha, c.concepto));
        cambios
    }

    /// Valores que empiezan a regir exactamente ese día.
    pub fn cambios_del_dia(&self, dia: Fecha) -> Vec<Cambio> {
        self.cambios(dia.anterior(), dia)
    }
}

fn leer_valor(concepto: Concepto, texto: &str) -> Option<Valor> {
    match concepto {
        Concepto::SalarioMinimo | Concepto::AuxilioTransporte => {
            let n: i64 = texto.parse().ok()?;
            (n > 0).then(|| Valor::Pesos(Pesos::new(n)))
        }
        Concepto::JornadaSemanal | Concepto::RecargoDominical => {
            let n: u32 = texto.parse().ok()?;
            (n > 0).then_some(Valor::Numero(n))
        }
        Concepto::InicioNoche => {
            let (h, m) = texto.split_once(':')?;
            Hora::new(h.parse().ok()?, m.parse().ok()?).map(Valor::Hora)
        }
    }
}

fn pesos(v: Valor) -> Pesos {
    match v {
        Valor::Pesos(p) => p,
        _ => unreachable!("el archivo se valida al leerlo"),
    }
}

fn numero(v: Valor) -> u32 {
    match v {
        Valor::Numero(n) => n,
        _ => unreachable!("el archivo se valida al leerlo"),
    }
}

fn mostrar(l: &Linea) -> String {
    match (l.concepto, l.valor) {
        (_, Valor::Pesos(p)) => p.to_string(),
        (Concepto::JornadaSemanal, Valor::Numero(n)) => format!("{n} h"),
        (_, Valor::Numero(n)) => format!("{n} %"),
        (_, Valor::Hora(h)) => h.to_string(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_archivo_oficial_es_valido_y_completo() {
        let v = Vigencias::oficiales();
        for c in Concepto::TODOS {
            assert!(v.linea(c, crate::fecha(2023, 1, 1)).is_ok(), "{c:?}");
        }
    }
}
