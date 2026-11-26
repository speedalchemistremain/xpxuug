#![allow(non_snake_case)]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh

#[cfg(feature = "wasm")]
use orca_whirlpools_macros::wasm_expose;

/// The maximum number of positions in a position bundle.
#[cfg_attr(feature = "wasm", wasm_expose)]
pub const POSITION_BUNDLE_SIZE: usize = 256;
