// SOL Direction Arena — Solana Blitz v11 (Play the Market)
// Pola request-and-callback diadaptasi dari contoh resmi MagicBlock
// (github.com/magicblock-labs/solana-vrf, roll-dice example), dengan atribusi.
// Settlement ronde: byte pertama randomness VRF -> drift harga -2%..+2%,
// arah akhir (UP/DOWN) dibandingkan dengan pilihan pemain.
use anchor_lang::prelude::*;
use ephemeral_vrf_sdk::anchor::vrf;
use ephemeral_vrf_sdk::instructions::{create_request_randomness_ix, RequestRandomnessParams};
use ephemeral_vrf_sdk::types::SerializableAccountMeta;

declare_id!("11111111111111111111111111111111"); // ganti setelah `anchor keys sync` (devnet)

#[program]
pub mod sol_direction_arena {
    use super::*;

    pub fn enter_round(ctx: Context<EnterRound>, choice_up: bool, client_seed: u8) -> Result<()> {
        let arena = &mut ctx.accounts.arena;
        arena.player = ctx.accounts.payer.key();
        arena.choice_up = choice_up;
        arena.settled = false;
        let ix = create_request_randomness_ix(RequestRandomnessParams {
            payer: ctx.accounts.payer.key(),
            oracle_queue: ctx.accounts.oracle_queue.key(),
            callback_program_id: ID,
            callback_discriminator: instruction::CallbackSettleRound::DISCRIMINATOR.to_vec(),
            caller_seed: [client_seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: ctx.accounts.arena.key(),
                is_signer: false,
                is_writable: true,
            }]),
            ..Default::default()
        });
        ctx.accounts.invoke_signed_vrf(&ctx.accounts.payer.to_account_info(), &ix)?;
        Ok(())
    }

    /// Hanya bisa dipanggil VRF program setelah proof terverifikasi onchain.
    pub fn callback_settle_round(ctx: Context<CallbackSettleRound>, randomness: [u8; 32]) -> Result<()> {
        let arena = &mut ctx.accounts.arena;
        // drift basis points: -200..=+200 dari byte VRF pertama
        let drift_bps = (randomness[0] as i32 * 400 / 255) - 200;
        arena.drift_bps = drift_bps;
        arena.result_up = drift_bps >= 0;
        arena.won = arena.result_up == arena.choice_up;
        arena.settled = true;
        msg!("VRF settle drift={}bps up={} won={}", drift_bps, arena.result_up, arena.won);
        Ok(())
    }
}

#[vrf]
#[derive(Accounts)]
pub struct EnterRound<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init_if_needed, payer = payer, space = 8 + Arena::INIT_SPACE,
              seeds = [b"arena", payer.key().as_ref()], bump)]
    pub arena: Account<'info, Arena>,
    /// CHECK: MagicBlock VRF oracle queue (devnet: DEFAULT_QUEUE;
    /// Ephemeral Rollup: DEFAULT_EPHEMERAL_QUEUE)
    #[account(mut, address = ephemeral_vrf_sdk::consts::DEFAULT_QUEUE)]
    pub oracle_queue: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CallbackSettleRound<'info> {
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(mut)]
    pub arena: Account<'info, Arena>,
}

#[account]
#[derive(InitSpace)]
pub struct Arena {
    pub player: Pubkey,
    pub choice_up: bool,
    pub result_up: bool,
    pub won: bool,
    pub settled: bool,
    pub drift_bps: i32,
}
