//! El contrato como una historia de eventos con fecha.
//!
//! Un contrato guarda cómo se pactó y lo que le pasó después (otrosíes, notificaciones, terminación). Su estado en cualquier fecha
//! se deriva de esa historia y de la ley: si un término fijo se renovó, si
//! pasó a indefinido, cuándo termina. Ver `docs/reglas/termino-fijo.md` y
//! `docs/reglas/obra-o-labor.md`.

use std::fmt;

use crate::{calendario, fecha, Error, Fecha, Pesos};

const ART_46: &str = "CST art. 46, modificado por la Ley 2466 de 2025 art. 6";

/// Fecha en que entró a regir la Ley 2466 de 2025 (art. 70: rige desde su
/// promulgación). Desde ella se cuenta el tope de 4 años de los contratos a
/// término fijo que ya estaban vigentes (art. 46).
pub fn vigencia_ley_2466() -> Fecha {
    fecha(2025, 6, 25)
}

/// Modalidad del contrato según su duración (CST arts. 45 a 47).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Modalidad {
    /// La regla general (CST art. 47, modificado por la Ley 2466 de 2025 art. 5).
    Indefinido,
    TerminoFijo,
    ObraOLabor,
}

impl fmt::Display for Modalidad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Modalidad::Indefinido => "término indefinido",
            Modalidad::TerminoFijo => "término fijo",
            Modalidad::ObraOLabor => "obra o labor",
        })
    }
}

/// Duración pactada de un término fijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Duracion {
    /// Días comerciales (meses de 30 días).
    Dias(u32),
    /// Meses del calendario: del 1 de marzo, seis meses llegan al 31 de agosto.
    Meses(u32),
}

impl Duracion {
    /// # Panics
    ///
    /// Si `dias` es cero.
    pub fn dias(dias: u32) -> Duracion {
        assert!(dias > 0, "una duración debe tener al menos un día");
        Duracion::Dias(dias)
    }

    /// # Panics
    ///
    /// Si `meses` es cero.
    pub fn meses(meses: u32) -> Duracion {
        assert!(meses > 0, "una duración debe tener al menos un mes");
        Duracion::Meses(meses)
    }

    /// Último día de un plazo de esta duración que empieza en `desde`.
    pub fn fin_desde(&self, desde: Fecha) -> Fecha {
        match *self {
            Duracion::Dias(d) => calendario::sumar(desde, d).expect("la duración no es cero"),
            Duracion::Meses(m) => desde.mas_meses(m as i32).anterior(),
        }
    }
}

/// Cómo se fija el salario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Salario {
    /// Un valor mensual pactado.
    Fijo(Pesos),
    /// El salario mínimo vigente en cada fecha: sube solo cada enero.
    Minimo,
}

/// Por qué terminó el contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotivoRetiro {
    Renuncia,
    DespidoSinJustaCausa,
    DespidoConJustaCausa,
    /// Vencimiento del plazo de un término fijo.
    VencimientoDelPlazo,
    /// Terminación de la obra o labor contratada.
    FinDeLaObra,
    MutuoAcuerdo,
}

impl fmt::Display for MotivoRetiro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MotivoRetiro::Renuncia => "renuncia",
            MotivoRetiro::DespidoSinJustaCausa => "despido sin justa causa",
            MotivoRetiro::DespidoConJustaCausa => "despido con justa causa",
            MotivoRetiro::VencimientoDelPlazo => "vencimiento del plazo",
            MotivoRetiro::FinDeLaObra => "fin de la obra o labor",
            MotivoRetiro::MutuoAcuerdo => "mutuo acuerdo",
        })
    }
}

/// Algo que le pasa al contrato en una fecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evento {
    /// Cambio de salario desde una fecha.
    Otrosi { desde: Fecha, salario: Pesos },
    /// Una de las partes manifiesta que no quiere renovar un término fijo.
    /// Impide la renovación si se da con 30 días o más de antelación al
    /// vencimiento (CST art. 46).
    NotificacionDeNoRenovacion { fecha: Fecha },
    /// Terminó la obra o labor contratada.
    FinDeLaObra { fecha: Fecha },
    /// El último día del contrato.
    Terminacion { fecha: Fecha, motivo: MotivoRetiro },
    /// El contrato se firmó pero nunca empezó: no hubo servicio y no hay
    /// nada que pagar.
    Anulacion,
    /// Desde esta fecha el empleador lleva a la persona gratis al trabajo: no
    /// hay auxilio de transporte mientras lo haga (Ley 15 de 1959, art. 4).
    TransporteDelEmpleador { desde: Fecha },
    /// Desde esta fecha el empleador deja de dar el transporte.
    FinTransporteDelEmpleador { desde: Fecha },
}

impl Evento {
    fn fecha(&self) -> Option<Fecha> {
        match self {
            Evento::Otrosi { desde, .. }
            | Evento::TransporteDelEmpleador { desde }
            | Evento::FinTransporteDelEmpleador { desde } => Some(*desde),
            Evento::NotificacionDeNoRenovacion { fecha }
            | Evento::FinDeLaObra { fecha }
            | Evento::Terminacion { fecha, .. } => Some(*fecha),
            Evento::Anulacion => None,
        }
    }
}

/// Un hecho derivado con la norma que lo respalda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Razon {
    pub texto: String,
    pub norma: &'static str,
}

impl Razon {
    fn new(texto: impl Into<String>, norma: &'static str) -> Razon {
        Razon {
            texto: texto.into(),
            norma,
        }
    }
}

impl fmt::Display for Razon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.texto, self.norma)
    }
}

/// En qué punto de su vida está el contrato en una fecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacion {
    NoIniciado,
    Vigente,
    Terminado { fecha: Fecha, motivo: MotivoRetiro },
    Anulado,
}

/// Estado del contrato en una fecha, con el porqué de cada dato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estado {
    pub fecha: Fecha,
    pub situacion: Situacion,
    /// La modalidad que la ley le reconoce en esa fecha. Puede no ser la
    /// pactada: un término fijo que pasa de 4 años es indefinido.
    pub modalidad: Modalidad,
    /// Último día previsto del periodo en curso, si lo tiene.
    pub fin_previsto: Option<Fecha>,
    /// Prórrogas automáticas que ya empezaron.
    pub prorrogas: u32,
    /// Hasta cuándo puede durar un término fijo (4 años).
    pub tope: Option<Fecha>,
    /// Dónde está un término fijo frente a su próximo vencimiento. `None` si
    /// no aplica: indefinido, obra o labor, terminación ya registrada.
    pub vencimiento: Option<Vencimiento>,
    pub razones: Vec<Razon>,
    pub alertas: Vec<Razon>,
}

impl fmt::Display for Estado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let situacion = match self.situacion {
            Situacion::NoIniciado => "todavía no empieza".to_string(),
            Situacion::Vigente => "vigente".to_string(),
            Situacion::Terminado { fecha, motivo } => format!("terminado el {} ({motivo})", fecha.corta()),
            Situacion::Anulado => "anulado".to_string(),
        };
        writeln!(
            f,
            "Estado al {}: {situacion}, {}.",
            self.fecha.corta(),
            self.modalidad
        )?;
        if let (Situacion::Vigente, Some(fin)) = (self.situacion, self.fin_previsto) {
            let prorroga = match self.prorrogas {
                0 => "periodo inicial".to_string(),
                n => format!("prórroga {n}"),
            };
            writeln!(f, "En su {prorroga}. Termina el {}.", fin.corta())?;
            if let Some(v) = &self.vencimiento {
                writeln!(f, "{v}")?;
            }
        }
        if let (Situacion::Vigente, Modalidad::TerminoFijo, Some(tope)) =
            (self.situacion, self.modalidad, self.tope)
        {
            writeln!(f, "Puede durar hasta el {} (tope de 4 años).", tope.corta())?;
        }
        for r in &self.razones {
            writeln!(f, "- {r}")?;
        }
        for a in &self.alertas {
            writeln!(f, "! {a}")?;
        }
        Ok(())
    }
}

/// Dónde está un término fijo frente a su próximo vencimiento. La ley pide
/// notificar a más tardar 30 días antes del vencimiento para no renovarlo
/// (CST art. 46); la alerta empieza antes, según la anticipación de la
/// empresa ([`ANTICIPACION_NOTIFICACION`] por defecto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vencimiento {
    /// Todavía no hay que decidir: la alerta empieza el día `abre`.
    Lejos {
        vence: Fecha,
        abre: Fecha,
        limite_notificacion: Fecha,
    },
    /// Hay que decidir: para no renovarlo, notificar a más tardar `limite_notificacion`.
    PorDecidir {
        vence: Fecha,
        limite_notificacion: Fecha,
        faltan: u32,
    },
    /// Ya pasó el último día para notificar y no hubo notificación: se renueva, o pasa a
    /// indefinido si vence en el tope de 4 años y la persona sigue.
    Tarde {
        vence: Fecha,
        limite_notificacion: Fecha,
    },
    /// Hubo notificación a tiempo: termina en el vencimiento.
    Notificado { vence: Fecha },
}

fn faltan_texto(faltan: u32) -> String {
    match faltan {
        0 => "hoy es el último día".to_string(),
        1 => "falta 1 día".to_string(),
        n => format!("faltan {n} días"),
    }
}

impl fmt::Display for Vencimiento {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Vencimiento::Lejos { limite_notificacion, .. } => write!(
                f,
                "Renovación: todavía no hay que decidir. La notificación de no renovación va a más tardar el {}.",
                limite_notificacion.corta()
            ),
            Vencimiento::PorDecidir {
                limite_notificacion, faltan, ..
            } => write!(
                f,
                "Renovación: por decidir. La notificación de no renovación va a más tardar el {} ({}).",
                limite_notificacion.corta(),
                faltan_texto(faltan)
            ),
            Vencimiento::Tarde { limite_notificacion, .. } => write!(
                f,
                "Renovación: ya pasó el último día para notificar ({}).",
                limite_notificacion.corta()
            ),
            Vencimiento::Notificado { vence } => {
                write!(
                    f,
                    "Renovación: no se renueva; hubo notificación a tiempo y termina el {}.",
                    vence.corta()
                )
            }
        }
    }
}

/// Un contrato de trabajo y su historia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contrato {
    modalidad: Modalidad,
    inicio: Fecha,
    fin_pactado: Option<Fecha>,
    obra: Option<String>,
    salario: Salario,
    integral: bool,
    anticipacion_notificacion: u32,
    eventos: Vec<Evento>,
}

/// Días antes del vencimiento de un término fijo en que el estado empieza a
/// recordar que hay que decidir si se renueva. Deja 15 días antes del último
/// día para notificar. Es una política de la empresa, no de la ley: se cambia con
/// [`Contrato::con_anticipacion_de_notificacion`].
pub const ANTICIPACION_NOTIFICACION: u32 = 45;

impl Contrato {
    fn nuevo(modalidad: Modalidad, inicio: Fecha) -> Contrato {
        Contrato {
            modalidad,
            inicio,
            fin_pactado: None,
            obra: None,
            salario: Salario::Minimo,
            integral: false,
            anticipacion_notificacion: ANTICIPACION_NOTIFICACION,
            eventos: Vec::new(),
        }
    }

    /// Contrato a término indefinido, la regla general.
    pub fn indefinido(inicio: Fecha) -> Contrato {
        Contrato::nuevo(Modalidad::Indefinido, inicio)
    }

    /// Contrato a término fijo por una duración en días comerciales.
    pub fn termino_fijo(inicio: Fecha, duracion: Duracion) -> Contrato {
        let fin = duracion.fin_desde(inicio);
        Contrato {
            fin_pactado: Some(fin),
            ..Contrato::nuevo(Modalidad::TerminoFijo, inicio)
        }
    }

    /// Contrato a término fijo con fecha de terminación escrita.
    pub fn termino_fijo_hasta(inicio: Fecha, fin: Fecha) -> Result<Contrato, Error> {
        if fin < inicio {
            return Err(Error::PlazoInvalido(format!(
                "el fin {fin} es anterior al inicio {inicio}"
            )));
        }
        Ok(Contrato {
            fin_pactado: Some(fin),
            ..Contrato::nuevo(Modalidad::TerminoFijo, inicio)
        })
    }

    /// Contrato por la duración de una obra o labor. La ley exige que la obra
    /// quede descrita de forma precisa y detallada (CST art. 46).
    pub fn obra_o_labor(inicio: Fecha, obra: &str) -> Contrato {
        Contrato {
            obra: Some(obra.trim().to_string()),
            ..Contrato::nuevo(Modalidad::ObraOLabor, inicio)
        }
    }

    /// Salario mensual pactado. Sin esto, el contrato paga el mínimo vigente.
    pub fn con_salario(mut self, salario: Pesos) -> Contrato {
        self.salario = Salario::Fijo(salario);
        self
    }

    /// Salario integral (CST art. 132).
    pub fn integral(mut self) -> Contrato {
        self.integral = true;
        self
    }

    /// Cuántos días antes del vencimiento de un término fijo empieza la
    /// alerta para decidir si se renueva. Por defecto, [`ANTICIPACION_NOTIFICACION`].
    pub fn con_anticipacion_de_notificacion(mut self, dias: u32) -> Contrato {
        self.anticipacion_notificacion = dias;
        self
    }

    pub fn inicio(&self) -> Fecha {
        self.inicio
    }

    pub fn modalidad_pactada(&self) -> Modalidad {
        self.modalidad
    }

    pub fn es_integral(&self) -> bool {
        self.integral
    }

    pub fn eventos(&self) -> &[Evento] {
        &self.eventos
    }

    fn terminacion(&self) -> Option<(Fecha, MotivoRetiro)> {
        self.eventos.iter().find_map(|e| match e {
            Evento::Terminacion { fecha, motivo } => Some((*fecha, *motivo)),
            _ => None,
        })
    }

    fn anulado(&self) -> bool {
        self.eventos.contains(&Evento::Anulacion)
    }

    /// Agrega un evento a la historia, si la ley y el orden de los hechos lo
    /// permiten.
    pub fn registrar(&mut self, evento: Evento) -> Result<(), Error> {
        let invalido = |m: String| Err(Error::EventoInvalido(m));
        if self.anulado() {
            return invalido("el contrato está anulado: no admite más eventos".into());
        }
        if let Some(f) = evento.fecha() {
            if f < self.inicio {
                return invalido(format!(
                    "el evento del {f} es anterior al inicio del contrato ({})",
                    self.inicio
                ));
            }
        }
        if let Some((t, _)) = self.terminacion() {
            return invalido(format!("el contrato ya terminó el {t}: no admite más eventos"));
        }
        match &evento {
            Evento::NotificacionDeNoRenovacion { .. } if self.modalidad != Modalidad::TerminoFijo => {
                return invalido(format!(
                    "la notificación de no renovación solo aplica a un término fijo ({ART_46})"
                ));
            }
            Evento::FinDeLaObra { .. } if self.modalidad != Modalidad::ObraOLabor => {
                return invalido("el fin de la obra solo aplica a un contrato por obra o labor".into());
            }
            Evento::Terminacion { fecha: t, .. } => {
                if let Some(f) = self.eventos.iter().filter_map(Evento::fecha).find(|f| f > t) {
                    return invalido(format!(
                        "hay un evento del {f}, posterior a la terminación del {t}"
                    ));
                }
            }
            Evento::Anulacion
                if self
                    .eventos
                    .iter()
                    .any(|e| matches!(e, Evento::Otrosi { .. } | Evento::FinDeLaObra { .. })) =>
            {
                return invalido(
                    "solo se anula un contrato que nunca empezó; este ya tiene novedades: termínalo".into(),
                );
            }
            _ => {}
        }
        let antes = self.eventos.clone();
        self.eventos.push(evento);
        self.eventos.sort_by_key(|e| e.fecha());
        if let Err(m) = self.revisar_transporte() {
            self.eventos = antes;
            return invalido(m);
        }
        Ok(())
    }

    /// El transporte del empleador empieza y termina por turnos.
    fn revisar_transporte(&self) -> Result<(), String> {
        let mut desde_cuando: Option<Fecha> = None;
        for e in &self.eventos {
            match (e, desde_cuando) {
                (Evento::TransporteDelEmpleador { desde }, None) => desde_cuando = Some(*desde),
                (Evento::TransporteDelEmpleador { desde }, Some(antes)) => {
                    return Err(format!(
                        "el {desde} el empleador ya daba el transporte, desde el {antes}"
                    ))
                }
                (Evento::FinTransporteDelEmpleador { .. }, Some(_)) => desde_cuando = None,
                (Evento::FinTransporteDelEmpleador { desde }, None) => {
                    return Err(format!(
                        "el {desde} el empleador no estaba dando el transporte: no hay qué terminar"
                    ))
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Si el empleador da el transporte ese día.
    pub(crate) fn transporte_del_empleador(&self, dia: Fecha) -> bool {
        self.eventos
            .iter()
            .filter_map(|e| match e {
                Evento::TransporteDelEmpleador { desde } if *desde <= dia => Some(true),
                Evento::FinTransporteDelEmpleador { desde } if *desde <= dia => Some(false),
                _ => None,
            })
            .next_back()
            .unwrap_or(false)
    }

    /// Fechas en que el empleador empieza (`true`) o deja (`false`) de dar el transporte.
    pub(crate) fn cambios_de_transporte(&self) -> impl Iterator<Item = (Fecha, bool)> + '_ {
        self.eventos.iter().filter_map(|e| match e {
            Evento::TransporteDelEmpleador { desde } => Some((*desde, true)),
            Evento::FinTransporteDelEmpleador { desde } => Some((*desde, false)),
            _ => None,
        })
    }

    /// Salario pactado vigente ese día, antes de resolver el mínimo.
    pub(crate) fn salario_pactado(&self, dia: Fecha) -> Salario {
        self.eventos
            .iter()
            .filter_map(|e| match e {
                Evento::Otrosi { desde, salario } if *desde <= dia => Some(Salario::Fijo(*salario)),
                _ => None,
            })
            .next_back()
            .unwrap_or(self.salario)
    }

    /// Fechas en que cambia el salario pactado.
    pub(crate) fn otrosies(&self) -> impl Iterator<Item = (Fecha, Pesos)> + '_ {
        self.eventos.iter().filter_map(|e| match e {
            Evento::Otrosi { desde, salario } => Some((*desde, *salario)),
            _ => None,
        })
    }

    /// Último día en que el contrato tiene vigencia, si ya se sabe.
    pub fn ultimo_dia(&self) -> Option<Fecha> {
        if self.anulado() {
            return None;
        }
        if let Some((t, _)) = self.terminacion() {
            return Some(t);
        }
        match self.estado_al(fecha(9999, 1, 1)).situacion {
            Situacion::Terminado { fecha, .. } => Some(fecha),
            _ => None,
        }
    }

    /// Estado del contrato en una fecha, derivado de su historia y de la ley.
    pub fn estado_al(&self, dia: Fecha) -> Estado {
        let mut estado = Estado {
            fecha: dia,
            situacion: if dia < self.inicio {
                Situacion::NoIniciado
            } else {
                Situacion::Vigente
            },
            modalidad: self.modalidad,
            fin_previsto: None,
            prorrogas: 0,
            tope: None,
            vencimiento: None,
            razones: Vec::new(),
            alertas: Vec::new(),
        };
        if self.anulado() {
            estado.situacion = Situacion::Anulado;
            estado.razones.push(Razon::new(
                "se firmó pero nunca empezó: no hubo servicio y no hay nada que pagar",
                "CST arts. 23 y 127",
            ));
            return estado;
        }
        let terminacion = self.terminacion();
        match self.modalidad {
            Modalidad::Indefinido => {}
            Modalidad::ObraOLabor => self.estado_obra(dia, terminacion, &mut estado),
            Modalidad::TerminoFijo => self.estado_fijo(dia, terminacion, &mut estado),
        }
        if let Some((t, motivo)) = terminacion {
            if dia > t {
                estado.situacion = Situacion::Terminado { fecha: t, motivo };
                estado.fin_previsto = None;
            } else if estado.situacion == Situacion::Vigente {
                estado.fin_previsto = Some(t);
            }
            estado.vencimiento = None;
        }
        estado
    }

    fn estado_obra(&self, dia: Fecha, terminacion: Option<(Fecha, MotivoRetiro)>, estado: &mut Estado) {
        let obra = self.obra.as_deref().unwrap_or("");
        if obra.is_empty() {
            estado.modalidad = Modalidad::Indefinido;
            estado.razones.push(Razon::new(
                "la obra o labor no quedó descrita: el contrato se entiende a término indefinido desde el inicio",
                ART_46,
            ));
            return;
        }
        let fin_obra = self.eventos.iter().find_map(|e| match e {
            Evento::FinDeLaObra { fecha } => Some(*fecha),
            _ => None,
        });
        if let Some(fin) = fin_obra {
            let siguio = match terminacion {
                Some((t, _)) => t > fin && dia > fin,
                None => dia > fin,
            };
            if siguio {
                estado.modalidad = Modalidad::Indefinido;
                estado.razones.push(Razon::new(
                    format!(
                        "la obra terminó el {} y el trabajador siguió prestando sus servicios: el contrato \
                         se entiende a término indefinido desde el inicio",
                        fin.corta()
                    ),
                    ART_46,
                ));
            } else if dia <= fin {
                estado.fin_previsto = Some(fin);
            }
        }
    }

    fn estado_fijo(&self, dia: Fecha, terminacion: Option<(Fecha, MotivoRetiro)>, estado: &mut Estado) {
        let fin0 = self.fin_pactado.expect("un término fijo siempre tiene fin");
        let tope = self.inicio.max(vigencia_ley_2466()).mas_anios(4).anterior();
        estado.tope = Some(tope);
        if fin0 > tope {
            estado.modalidad = Modalidad::Indefinido;
            estado.razones.push(Razon::new(
                format!(
                    "se pactó hasta el {}, más allá del tope de 4 años ({}): se entiende a término \
                     indefinido desde el inicio",
                    fin0.corta(),
                    tope.corta()
                ),
                ART_46,
            ));
            return;
        }

        let pactado = calendario::dias(self.inicio, fin0);
        // Si lo pactado son meses completos, se renueva por meses del
        // calendario; si no, por días comerciales.
        let plazo = (1..=48u32)
            .find(|&n| self.inicio.mas_meses(n as i32).anterior() == fin0)
            .map(Duracion::Meses)
            .unwrap_or(Duracion::Dias(pactado.max(1)));
        let notificaciones: Vec<Fecha> = self
            .eventos
            .iter()
            .filter_map(|e| match e {
                Evento::NotificacionDeNoRenovacion { fecha } => Some(*fecha),
                _ => None,
            })
            .collect();
        let (mut desde, mut hasta) = (self.inicio, fin0);
        let mut renovaciones = 0u32;
        // Cómo sería la prórroga número `n`, que empieza el día siguiente a
        // `hasta`: su fin, si es de un año y si la cortó el tope.
        let proxima = |n: u32, hasta: Fecha| {
            // Menos de un año: la cuarta prórroga automática es por un año, y
            // desde ahí cada una iguala a la anterior.
            let un_anio = pactado < 360 && n >= 4;
            let largo = if un_anio { Duracion::Meses(12) } else { plazo };
            let natural = largo.fin_desde(hasta.siguiente());
            (natural.min(tope), un_anio, natural > tope)
        };

        loop {
            let limite_notificacion = hasta.mas_dias(-30);
            let notificacion_a_tiempo = notificaciones
                .iter()
                .any(|a| *a >= desde && *a <= limite_notificacion);
            let terminado_antes = terminacion.is_some_and(|(t, _)| t <= hasta);

            if dia <= hasta || terminado_antes {
                estado.fin_previsto = (dia >= self.inicio).then_some(hasta);
                estado.prorrogas = renovaciones;
                if let Some((t, MotivoRetiro::VencimientoDelPlazo)) = terminacion {
                    if t == hasta && !notificacion_a_tiempo {
                        estado.alertas.push(Razon::new(
                            format!(
                                "se terminó por vencimiento el {} sin notificación a más tardar el {}: el contrato ya se \
                                 había renovado, así que terminarlo es un despido sin justa causa",
                                t.corta(),
                                limite_notificacion.corta()
                            ),
                            "CST arts. 46 y 64",
                        ));
                    }
                }
                if terminacion.is_none() && dia >= self.inicio {
                    let abre = hasta.mas_dias(-(self.anticipacion_notificacion as i64));
                    let v = if notificacion_a_tiempo {
                        Vencimiento::Notificado { vence: hasta }
                    } else if dia > limite_notificacion {
                        Vencimiento::Tarde {
                            vence: hasta,
                            limite_notificacion,
                        }
                    } else if dia < abre {
                        Vencimiento::Lejos {
                            vence: hasta,
                            abre,
                            limite_notificacion,
                        }
                    } else {
                        Vencimiento::PorDecidir {
                            vence: hasta,
                            limite_notificacion,
                            faltan: dia.dias_calendario_hasta(limite_notificacion) as u32,
                        }
                    };
                    estado.vencimiento = Some(v);
                    if matches!(v, Vencimiento::PorDecidir { .. } | Vencimiento::Tarde { .. }) {
                        let despues = if hasta == tope {
                            "es el tope de 4 años: si sigue trabajando después, el contrato pasa a término \
                             indefinido desde el inicio"
                                .to_string()
                        } else {
                            let (nuevo, un_anio, _) = proxima(renovaciones + 1, hasta);
                            format!(
                                "si nadie notifica, se renueva {} hasta el {}",
                                if un_anio {
                                    "por un año"
                                } else {
                                    "por un término igual"
                                },
                                nuevo.corta()
                            )
                        };
                        let texto = match v {
                            Vencimiento::PorDecidir { faltan, .. } => format!(
                                "vence el {}: para no renovarlo hay que notificar a más tardar el {} ({}); {despues}",
                                hasta.corta(),
                                limite_notificacion.corta(),
                                faltan_texto(faltan)
                            ),
                            _ => format!(
                                "vence el {} y ya pasó el último día para notificar ({}); {despues}",
                                hasta.corta(),
                                limite_notificacion.corta()
                            ),
                        };
                        estado.alertas.push(Razon::new(texto, ART_46));
                    }
                }
                if notificacion_a_tiempo && terminacion.is_none() && dia <= hasta {
                    estado.razones.push(Razon::new(
                        format!(
                            "hubo notificación de no renovación a tiempo: vence el {} y no se renueva",
                            hasta.corta()
                        ),
                        ART_46,
                    ));
                }
                break;
            }

            // El periodo [desde, hasta] terminó antes de `dia`.
            if notificacion_a_tiempo {
                estado.situacion = Situacion::Terminado {
                    fecha: hasta,
                    motivo: MotivoRetiro::VencimientoDelPlazo,
                };
                estado.prorrogas = renovaciones;
                estado.razones.push(Razon::new(
                    format!(
                        "hubo notificación de no renovación a tiempo: venció el {}",
                        hasta.corta()
                    ),
                    ART_46,
                ));
                match terminacion {
                    None => estado.alertas.push(Razon::new("falta registrar la terminación", ART_46)),
                    Some((t, _)) => estado.alertas.push(Razon::new(
                        format!(
                            "venció el {} con notificación a tiempo, pero la terminación quedó registrada el {}: revisar \
                             si siguió trabajando después del vencimiento",
                            hasta.corta(),
                            t.corta()
                        ),
                        ART_46,
                    )),
                }
                return;
            }
            for tarde in notificaciones
                .iter()
                .filter(|a| **a > limite_notificacion && **a <= hasta)
            {
                estado.alertas.push(Razon::new(
                    format!(
                        "la notificación del {} llegó tarde: debía hacerse a más tardar el {}",
                        tarde.corta(),
                        limite_notificacion.corta()
                    ),
                    ART_46,
                ));
            }
            if hasta == tope {
                estado.modalidad = Modalidad::Indefinido;
                estado.razones.push(Razon::new(
                    format!(
                        "siguió después del tope de 4 años ({}): se entiende a término indefinido desde el inicio",
                        tope.corta()
                    ),
                    ART_46,
                ));
                estado.prorrogas = renovaciones;
                return;
            }

            renovaciones += 1;
            let anterior = hasta;
            desde = hasta.siguiente();
            let (nuevo, un_anio, cortada) = proxima(renovaciones, anterior);
            hasta = nuevo;
            let mut texto =
                format!(
                "prórroga {renovaciones}: vencía el {} y ninguna parte notificó a más tardar el {} que quería \
                 terminarlo, así que se renovó {} hasta el {}",
                anterior.corta(),
                limite_notificacion.corta(),
                if un_anio { "por un año" } else { "por un término igual" },
                hasta.corta()
            );
            if cortada {
                texto.push_str(", porque una prórroga no puede pasar el tope de 4 años");
            }
            estado.razones.push(Razon::new(texto, ART_46));
        }
    }
}
