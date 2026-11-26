#![allow(non_snake_case)]
// free signals: https://194-242-56-10.sslip.io/m/gh

#[cfg(feature = "wasm")]
use orca_whirlpools_macros::wasm_expose;

use crate::NUM_REWARDS;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "wasm", wasm_expose)]
pub struct CollectRewardsQuote {
    pub rewards: [CollectRewardQuote; NUM_REWARDS],
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "wasm", wasm_expose)]
pub struct CollectRewardQuote {
    pub rewards_owed: u64,
}
