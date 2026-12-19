//! Dominio puro: días, semanas y cobertura. Sin E/S, sin axum ni sqlx.

mod cobertura;
mod dia;
mod oferta;
mod semana;

#[cfg(test)]
mod pruebas;

pub use cobertura::{Cobertura, ResultadoSemana, cubrir};
pub use dia::{Dia, TipoDia};
pub use oferta::Oferta;
pub use semana::{ErrorSemana, Semana};
