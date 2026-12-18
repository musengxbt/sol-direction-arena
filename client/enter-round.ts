// Client devnet (sketsa terverifikasi pola, belum dieksekusi — butuh wallet devnet museng).
// npm i @coral-xyz/anchor @solana/web3.js ; anchor build && anchor deploy --provider.cluster devnet
import { Connection, PublicKey } from "@solana/web3.js";
export const DEVNET_RPC = "https://api.devnet.solana.com";
export const connection = new Connection(DEVNET_RPC, "confirmed");
// Alur: wallet connect (Phantom, devnet) -> program.methods.enterRound(choiceUp, seed)
//   .accounts({ payer, arena PDA, oracleQueue: DEFAULT_QUEUE }).rpc()
// -> dengarkan perubahan akun arena sampai settled=true (callback VRF).
export const arenaPda = (programId: PublicKey, player: PublicKey) =>
  PublicKey.findProgramAddressSync([Buffer.from("arena"), player.toBuffer()], programId)[0];
