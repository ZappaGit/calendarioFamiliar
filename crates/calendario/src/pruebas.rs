//! Ayudas compartidas por las pruebas unitarias del dominio.

use chrono::NaiveDate;

use crate::{Dia, Oferta, TipoDia};

pub fn fecha(anio: i32, mes: u32, dia_del_mes: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(anio, mes, dia_del_mes).expect("fecha de prueba válida")
}

pub fn dia(anio: i32, mes: u32, dia_del_mes: u32, tipo: TipoDia) -> Dia {
    Dia {
        fecha: fecha(anio, mes, dia_del_mes),
        tipo,
    }
}

pub fn oferta(id: &str, fecha: NaiveDate) -> Oferta {
    Oferta {
        id: id.to_string(),
        fecha,
    }
}
