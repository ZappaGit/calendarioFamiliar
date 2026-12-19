use chrono::NaiveDate;

use crate::Dia;

/// Número máximo de días que puede tener una semana (semanas parciales incluidas).
const MAX_DIAS_SEMANA: usize = 7;

/// Motivo por el que no se puede construir una semana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorSemana {
    NumeroDeDias(usize),
    DiasNoConsecutivos,
}

impl std::fmt::Display for ErrorSemana {
    fn fmt(&self, formateador: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NumeroDeDias(total) => write!(
                formateador,
                "una semana debe tener entre 1 y {MAX_DIAS_SEMANA} días, no {total}"
            ),
            Self::DiasNoConsecutivos => {
                write!(formateador, "los días de una semana deben ser consecutivos")
            }
        }
    }
}

impl std::error::Error for ErrorSemana {}

fn son_consecutivos(dias: &[Dia]) -> bool {
    dias.windows(2)
        .all(|par| matches!(par, [anterior, siguiente] if anterior.fecha.succ_opt() == Some(siguiente.fecha)))
}

/// Secuencia de 1 a 7 días consecutivos. Sus invariantes se comprueban al construirla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Semana {
    inicio: NaiveDate,
    dias: Vec<Dia>,
}

impl Semana {
    /// Valida que haya entre 1 y 7 días y que sean consecutivos.
    pub fn nueva(dias: Vec<Dia>) -> Result<Self, ErrorSemana> {
        let Some(primer_dia) = dias.first() else {
            return Err(ErrorSemana::NumeroDeDias(0));
        };
        let total = dias.len();
        if total > MAX_DIAS_SEMANA {
            return Err(ErrorSemana::NumeroDeDias(total));
        }
        if !son_consecutivos(&dias) {
            return Err(ErrorSemana::DiasNoConsecutivos);
        }
        let inicio = primer_dia.fecha;
        Ok(Self { inicio, dias })
    }

    pub fn inicio(&self) -> NaiveDate {
        self.inicio
    }

    pub fn dias(&self) -> &[Dia] {
        &self.dias
    }
}

#[cfg(test)]
mod tests {
    use chrono::Days;
    use proptest::prelude::*;

    use super::*;
    use crate::TipoDia;
    use crate::pruebas::{dia, fecha};

    fn dias_consecutivos(inicio: NaiveDate, longitud: u64) -> Vec<Dia> {
        (0..longitud)
            .map(|offset| Dia {
                fecha: inicio + Days::new(offset),
                tipo: TipoDia::Lectivo,
            })
            .collect()
    }

    #[test]
    fn semana_toma_como_inicio_su_primer_dia() {
        let semana = Semana::nueva(dias_consecutivos(fecha(2026, 3, 2), 3)).expect("semana válida");

        assert_eq!(semana.inicio(), fecha(2026, 3, 2));
    }

    #[test]
    fn semana_rechaza_mas_de_siete_dias() {
        let resultado = Semana::nueva(dias_consecutivos(fecha(2026, 3, 2), 8));

        assert_eq!(resultado, Err(ErrorSemana::NumeroDeDias(8)));
    }

    #[test]
    fn semana_rechaza_lista_vacia() {
        let resultado = Semana::nueva(Vec::new());

        assert_eq!(resultado, Err(ErrorSemana::NumeroDeDias(0)));
    }

    #[test]
    fn semana_rechaza_dias_no_consecutivos() {
        let saltado = vec![
            dia(2026, 3, 2, TipoDia::Lectivo),
            dia(2026, 3, 4, TipoDia::Lectivo),
        ];

        let resultado = Semana::nueva(saltado);

        assert_eq!(resultado, Err(ErrorSemana::DiasNoConsecutivos));
    }

    proptest! {
        #[test]
        fn laborables_entre_0_y_5(offset_inicio in 0u64..366, longitud in 1u64..=7) {
            let inicio = fecha(2026, 1, 1) + Days::new(offset_inicio);
            let semana = Semana::nueva(dias_consecutivos(inicio, longitud))
                .expect("semana válida");

            let laborables = semana.dias().iter().filter(|d| d.es_laborable()).count();

            prop_assert!(laborables <= 5);
        }
    }
}
