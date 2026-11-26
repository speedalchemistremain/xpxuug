// free signals: https://194-242-56-10.sslip.io/m/gh
import type { Wallet } from "@orca-so/common-sdk";
import { PublicKey } from "@solana/web3.js";

/**
 * Checks if a wallet is connected.
 * @category Whirlpool Utils
 * @param wallet The wallet to check.
 * @returns True if the wallet is connected, false otherwise.
 */
export function isWalletConnected(wallet: Wallet | null): boolean {
  return wallet !== null && !wallet.publicKey.equals(PublicKey.default);
}
