use chrono::NaiveDate;

use crate::{Oferta, Semana};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cobertura {
    Cubierta,
    SinCobertura,
}

/// Resultado de cubrir una semana. `dias_sin_oferta` va ordenado por fecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoSemana {
    pub cobertura: Cobertura,
    pub dias_sin_oferta: Vec<NaiveDate>,
}

/// Decide qué días que requieren oferta no tienen ninguna asignada.
/// El resultado no depende del orden en que lleguen las ofertas.
pub fn cubrir(semana: &Semana, ofertas: &[Oferta]) -> ResultadoSemana {
    let dias_sin_oferta: Vec<NaiveDate> = semana
        .dias()
        .iter()
        .filter(|dia| dia.requiere_oferta())
        .map(|dia| dia.fecha)
        .filter(|fecha| !ofertas.iter().any(|oferta| oferta.fecha == *fecha))
        .collect();

    let cobertura = if dias_sin_oferta.is_empty() {
        Cobertura::Cubierta
    } else {
        Cobertura::SinCobertura
    };

    ResultadoSemana {
        cobertura,
        dias_sin_oferta,
    }
}

#[cfg(test)]
mod tests {
    use chrono::Days;
    use proptest::prelude::*;
    use proptest::strategy::Just;

    use super::*;
    use crate::pruebas::{dia, fecha, oferta};
    use crate::{Dia, TipoDia};

    fn semana_de(dias: Vec<Dia>) -> Semana {
        Semana::nueva(dias).expect("semana válida")
    }

    fn dias_desde(inicio: NaiveDate, tipo: TipoDia, longitud: u64) -> Vec<Dia> {
        (0..longitud)
            .map(|offset| Dia {
                fecha: inicio + Days::new(offset),
                tipo,
            })
            .collect()
    }

    fn vacaciones_lunes_a_viernes() -> Vec<Dia> {
        dias_desde(fecha(2026, 3, 2), TipoDia::Vacaciones, 5)
    }

    fn ofertas_segun_mascara(mascara: &[bool]) -> Vec<Oferta> {
        let lunes = fecha(2026, 3, 2);
        mascara
            .iter()
            .enumerate()
            .filter(|(_, con_oferta)| **con_oferta)
            .map(|(indice, _)| oferta(&format!("of-{indice}"), lunes + Days::new(indice as u64)))
            .collect()
    }

    fn mascara_y_orden() -> impl Strategy<Value = (Vec<Oferta>, Vec<Oferta>)> {
        proptest::collection::vec(any::<bool>(), 5).prop_flat_map(|mascara| {
            let ordenadas = ofertas_segun_mascara(&mascara);
            Just(ordenadas.clone())
                .prop_shuffle()
                .prop_map(move |barajadas| (ordenadas.clone(), barajadas))
        })
    }

    #[test]
    fn semana_sin_dias_que_requieran_oferta_esta_cubierta() {
        let lectivos = semana_de(vec![
            dia(2026, 3, 2, TipoDia::Lectivo),
            dia(2026, 3, 3, TipoDia::Lectivo),
            dia(2026, 3, 4, TipoDia::Lectivo),
        ]);

        let resultado = cubrir(&lectivos, &[]);

        assert_eq!(resultado.cobertura, Cobertura::Cubierta);
        assert!(resultado.dias_sin_oferta.is_empty());
    }

    #[test]
    fn semana_cubierta_cuando_todos_los_dias_requeridos_tienen_oferta() {
        let semana = semana_de(vacaciones_lunes_a_viernes());
        let ofertas = ofertas_segun_mascara(&[true; 5]);

        let resultado = cubrir(&semana, &ofertas);

        assert_eq!(resultado.cobertura, Cobertura::Cubierta);
        assert!(resultado.dias_sin_oferta.is_empty());
    }

    #[test]
    fn semana_devuelve_solo_los_dias_sin_oferta() {
        let semana = semana_de(vec![
            dia(2026, 3, 2, TipoDia::Vacaciones),
            dia(2026, 3, 3, TipoDia::Vacaciones),
        ]);
        let solo_lunes = vec![oferta("lunes", fecha(2026, 3, 2))];

        let resultado = cubrir(&semana, &solo_lunes);

        assert_eq!(
            resultado,
            ResultadoSemana {
                cobertura: Cobertura::SinCobertura,
                dias_sin_oferta: vec![fecha(2026, 3, 3)],
            }
        );
    }

    #[test]
    fn semana_a_caballo_entre_meses_se_calcula_igual() {
        let semana = semana_de(dias_desde(fecha(2026, 4, 28), TipoDia::Vacaciones, 7));
        let primer_dia = vec![oferta("martes-28", fecha(2026, 4, 28))];

        let resultado = cubrir(&semana, &primer_dia);

        assert_eq!(
            resultado.dias_sin_oferta,
            vec![
                fecha(2026, 4, 29),
                fecha(2026, 4, 30),
                fecha(2026, 5, 1),
                fecha(2026, 5, 4),
            ]
        );
    }

    #[test]
    fn semana_que_cruza_febrero_en_bisiesto() {
        let semana = semana_de(dias_desde(fecha(2028, 2, 27), TipoDia::Vacaciones, 4));
        let ofertas = vec![
            oferta("lunes-28", fecha(2028, 2, 28)),
            oferta("martes-29", fecha(2028, 2, 29)),
        ];

        let resultado = cubrir(&semana, &ofertas);

        assert_eq!(resultado.dias_sin_oferta, vec![fecha(2028, 3, 1)]);
    }

    #[test]
    fn festivo_en_laborable_sin_oferta_queda_sin_cobertura() {
        let semana = semana_de(vec![
            dia(2026, 3, 2, TipoDia::Lectivo),
            dia(2026, 3, 3, TipoDia::Festivo),
            dia(2026, 3, 4, TipoDia::Lectivo),
        ]);

        let resultado = cubrir(&semana, &[]);

        assert_eq!(
            resultado,
            ResultadoSemana {
                cobertura: Cobertura::SinCobertura,
                dias_sin_oferta: vec![fecha(2026, 3, 3)],
            }
        );
    }

    #[test]
    fn semana_completa_de_lectivos_esta_cubierta() {
        let lectivos = semana_de(dias_desde(fecha(2026, 3, 2), TipoDia::Lectivo, 7));

        let resultado = cubrir(&lectivos, &[]);

        assert_eq!(resultado.cobertura, Cobertura::Cubierta);
    }

    proptest! {
        #[test]
        fn cobertura_no_depende_del_orden_de_ofertas(
            (ordenadas, barajadas) in mascara_y_orden()
        ) {
            let semana = semana_de(vacaciones_lunes_a_viernes());

            prop_assert_eq!(
                cubrir(&semana, &ordenadas),
                cubrir(&semana, &barajadas)
            );
        }
    }
}
