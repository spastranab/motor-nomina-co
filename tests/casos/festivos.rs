use std::collections::BTreeSet;

use motor_nomina_co::festivos::{del_anio, entre, es_festivo, pascua};
use motor_nomina_co::{fecha, DiaSemana};

#[test]
fn pascua_por_anio() {
    assert_eq!(pascua(2025), fecha(2025, 4, 20));
    assert_eq!(pascua(2026), fecha(2026, 4, 5));
    assert_eq!(pascua(2027), fecha(2027, 3, 28));
}

#[test]
fn los_18_festivos_de_2026() {
    let esperados = [
        (1, 1, "Año Nuevo"),
        (1, 12, "Reyes Magos"),
        (3, 23, "San José"),
        (4, 2, "Jueves Santo"),
        (4, 3, "Viernes Santo"),
        (5, 1, "Día del Trabajo"),
        (5, 18, "Ascensión del Señor"),
        (6, 8, "Corpus Christi"),
        (6, 15, "Sagrado Corazón"),
        (6, 29, "San Pedro y San Pablo"),
        (7, 20, "Independencia"),
        (8, 7, "Batalla de Boyacá"),
        (8, 17, "Asunción de la Virgen"),
        (10, 12, "12 de octubre"),
        (11, 2, "Todos los Santos"),
        (11, 16, "Independencia de Cartagena"),
        (12, 8, "Inmaculada Concepción"),
        (12, 25, "Navidad"),
    ];
    let obtenidos: Vec<_> = del_anio(2026).into_iter().map(|f| (f.fecha, f.nombre)).collect();
    let esperados: Vec<_> = esperados
        .iter()
        .map(|&(m, d, n)| (fecha(2026, m, d), n))
        .collect();
    assert_eq!(obtenidos, esperados);
}

#[test]
fn los_trasladables_caen_en_lunes() {
    for anio in 2023..=2030 {
        for f in del_anio(anio) {
            let fijo = matches!(
                f.nombre,
                "Año Nuevo"
                    | "Día del Trabajo"
                    | "Independencia"
                    | "Batalla de Boyacá"
                    | "Inmaculada Concepción"
                    | "Navidad"
                    | "Jueves Santo"
                    | "Viernes Santo"
            );
            if !fijo {
                assert_eq!(f.fecha.dia_semana(), DiaSemana::Lunes, "{anio}: {}", f.nombre);
            }
        }
    }
}

#[test]
fn en_2025_dos_festivos_cayeron_el_mismo_lunes() {
    // San Pedro y San Pablo (29 de junio, domingo) y el Sagrado Corazón
    // (Pascua más 68 días) pasaron los dos al lunes 30 de junio.
    let el_30: Vec<_> = del_anio(2025)
        .into_iter()
        .filter(|f| f.fecha == fecha(2025, 6, 30))
        .collect();
    assert_eq!(el_30.len(), 2);
    let dias: BTreeSet<_> = del_anio(2025).into_iter().map(|f| f.fecha).collect();
    assert_eq!(dias.len(), 17);
}

#[test]
fn festivos_de_un_rango() {
    // En la primera quincena de julio de 2026 no hay festivos; el 20 cae en la segunda.
    assert!(entre(fecha(2026, 7, 1), fecha(2026, 7, 15)).is_empty());
    assert_eq!(entre(fecha(2026, 7, 16), fecha(2026, 7, 31)).len(), 1);
    assert!(es_festivo(fecha(2026, 12, 25)));
    assert!(!es_festivo(fecha(2026, 12, 24)));
}
