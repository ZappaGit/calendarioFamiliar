use chrono::{Datelike, NaiveDate, Weekday};

/// Tipo de un día del calendario escolar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDia {
    Lectivo,
    Festivo,
    NoLectivo,
    Vacaciones,
}

/// Un día concreto con su tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dia {
    pub fecha: NaiveDate,
    pub tipo: TipoDia,
}

impl Dia {
    /// Lunes a viernes, sea cual sea su tipo.
    pub fn es_laborable(&self) -> bool {
        !matches!(self.fecha.weekday(), Weekday::Sat | Weekday::Sun)
    }

    /// Solo los días marcados como lectivos. Un festivo nunca lo es.
    pub fn es_lectivo(&self) -> bool {
        self.tipo == TipoDia::Lectivo
    }

    /// Un día necesita oferta si es laborable y no es lectivo.
    pub fn requiere_oferta(&self) -> bool {
        self.es_laborable() && !self.es_lectivo()
    }
}

#[cfg(test)]
mod tests {
    use crate::TipoDia;
    use crate::pruebas::dia;

    #[test]
    fn festivo_en_lunes_no_es_lectivo() {
        let festivo_lunes = dia(2026, 3, 2, TipoDia::Festivo);

        assert!(!festivo_lunes.es_lectivo());
    }

    #[test]
    fn dia_lectivo_no_requiere_oferta() {
        let lectivo_martes = dia(2026, 3, 3, TipoDia::Lectivo);

        assert!(!lectivo_martes.requiere_oferta());
    }

    #[test]
    fn vacaciones_en_laborable_requieren_oferta() {
        let vacaciones_miercoles = dia(2026, 3, 4, TipoDia::Vacaciones);

        assert!(vacaciones_miercoles.requiere_oferta());
    }

    #[test]
    fn fin_de_semana_no_requiere_oferta() {
        let no_lectivo_sabado = dia(2026, 3, 7, TipoDia::NoLectivo);

        assert!(!no_lectivo_sabado.requiere_oferta());
    }

    #[test]
    fn festivo_en_laborable_requiere_oferta() {
        let festivo_lunes = dia(2026, 3, 2, TipoDia::Festivo);

        assert!(festivo_lunes.requiere_oferta());
    }

    #[test]
    fn no_lectivo_en_laborable_requiere_oferta() {
        let no_lectivo_jueves = dia(2026, 3, 5, TipoDia::NoLectivo);

        assert!(no_lectivo_jueves.requiere_oferta());
    }
}
