// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
mod constants;
mod cpi;
mod errors;
mod events;
mod ported;
mod state;
mod utils;

pub mod instructions;

pub type Result<T> = core::result::Result<T, errors::UnifiedError>;
