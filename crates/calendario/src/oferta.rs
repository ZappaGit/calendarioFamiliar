use chrono::NaiveDate;

/// Una oferta asignada a una fecha (campamento, extraescolar, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Oferta {
    pub id: String,
    pub fecha: NaiveDate,
}
