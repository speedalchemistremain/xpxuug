#![allow(non_snake_case)]
// free signals: https://194-242-56-10.sslip.io/m/gh

#[cfg(feature = "wasm")]
use orca_whirlpools_macros::wasm_expose;

/// The number of reward tokens in a pool.
#[cfg_attr(feature = "wasm", wasm_expose)]
pub const NUM_REWARDS: usize = 3;
