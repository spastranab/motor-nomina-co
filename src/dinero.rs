use std::fmt;
use std::ops::{Add, AddAssign, Sub};

/// Valor en pesos colombianos.
///
/// Se guarda en centavos para no perder exactitud en las proporciones. Cada
/// regla dice dónde redondea: los aportes a seguridad social, por ejemplo,
/// tienen su propia regla de redondeo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Pesos(i64);

impl Pesos {
    pub const CERO: Pesos = Pesos(0);

    /// Crea un valor a partir de pesos enteros.
    pub const fn new(pesos: i64) -> Pesos {
        Pesos(pesos * 100)
    }

    pub const fn desde_centavos(centavos: i64) -> Pesos {
        Pesos(centavos)
    }

    pub const fn centavos(self) -> i64 {
        self.0
    }

    /// Multiplica por `num / den` y redondea al centavo, la mitad hacia arriba.
    pub fn proporcion(self, num: i64, den: i64) -> Pesos {
        assert!(den > 0, "el denominador debe ser positivo");
        let p = self.0 as i128 * num as i128;
        let d = den as i128;
        let q = if p >= 0 {
            (p + d / 2) / d
        } else {
            -((-p + d / 2) / d)
        };
        Pesos(q as i64)
    }

    /// Al peso más cercano; la mitad hacia arriba.
    pub fn al_peso(self) -> Pesos {
        self.proporcion(1, 100).veces(100)
    }

    /// Multiplica por un entero.
    pub const fn veces(self, n: i64) -> Pesos {
        Pesos(self.0 * n)
    }
}

impl fmt::Display for Pesos {
    /// Formato colombiano: `$1.750.905` o `$875.452,50`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let abs = self.0.unsigned_abs();
        let enteros = (abs / 100).to_string();
        let centavos = abs % 100;
        let mut miles = String::with_capacity(enteros.len() + enteros.len() / 3);
        for (i, c) in enteros.chars().enumerate() {
            if i > 0 && (enteros.len() - i) % 3 == 0 {
                miles.push('.');
            }
            miles.push(c);
        }
        if self.0 < 0 {
            f.write_str("-")?;
        }
        write!(f, "${miles}")?;
        if centavos != 0 {
            write!(f, ",{centavos:02}")?;
        }
        Ok(())
    }
}

impl Add for Pesos {
    type Output = Pesos;
    fn add(self, otro: Pesos) -> Pesos {
        Pesos(self.0 + otro.0)
    }
}

impl AddAssign for Pesos {
    fn add_assign(&mut self, otro: Pesos) {
        self.0 += otro.0;
    }
}

impl Sub for Pesos {
    type Output = Pesos;
    fn sub(self, otro: Pesos) -> Pesos {
        Pesos(self.0 - otro.0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Pesos;

    #[test]
    fn formato_colombiano() {
        assert_eq!(Pesos::new(1_750_905).to_string(), "$1.750.905");
        assert_eq!(Pesos::desde_centavos(87_545_250).to_string(), "$875.452,50");
        assert_eq!(Pesos::new(0).to_string(), "$0");
        assert_eq!(Pesos::new(-1_000).to_string(), "-$1.000");
    }

    #[test]
    fn al_peso_redondea_mitad_hacia_arriba() {
        assert_eq!(Pesos::desde_centavos(7_472_850).al_peso(), Pesos::new(74_729));
        assert_eq!(Pesos::desde_centavos(4_151_583).al_peso(), Pesos::new(41_516));
        assert_eq!(Pesos::desde_centavos(830_317).al_peso(), Pesos::new(8_303));
    }

    #[test]
    fn proporcion_redondea_mitad_hacia_arriba() {
        // 1 centavo × 1/2 = 0,5 centavos: sube a 1.
        assert_eq!(
            Pesos::desde_centavos(1).proporcion(1, 2),
            Pesos::desde_centavos(1)
        );
        // 2.000.000 / 210 = 9.523,8095...: queda en 9.523,81.
        assert_eq!(
            Pesos::new(2_000_000).proporcion(1, 210),
            Pesos::desde_centavos(952_381)
        );
    }
}
