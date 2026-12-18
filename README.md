# SOL Direction Arena — Solana Blitz v11 (Play the Market)

Prediction arena 60 detik: pemain tebak arah SOL (UP/DOWN), settlement ronde
memakai **MagicBlock VRF (SolanaVrf)** — randomness terverifikasi onchain
(RFC 9381 proof), jadi hasil tidak bisa dimanipulasi server/operator.

## Cara jalan (demo lokal, tanpa wallet)
Buka `index.html` di browser, atau: `python3 -m http.server -d . 8080`
Demo lokal mensimulasikan byte VRF dengan `crypto.getRandomValues` memakai
rumus drift yang sama persis dengan callback onchain.

## Arsitektur
- `index.html` — UI arena: harga, timer 60s, UP/DOWN, skor, riwayat ronde.
- `program/src/lib.rs` — program Anchor: `enter_round` meminta randomness ke
  SolanaVrf (`ephemeral-vrf-sdk` 0.18.2 (anchor-compat, Anchor 0.32), `DEFAULT_QUEUE` devnet;
  `DEFAULT_EPHEMERAL_QUEUE` bila didelegasikan ke Ephemeral Rollup),
  `callback_settle_round` (hanya signer VRF program) mengubah byte randomness
  jadi drift -2%..+2% dan menentukan menang/kalah.
  Pola diadaptasi dari contoh resmi magicblock-labs/solana-vrf (roll-dice),
  dengan atribusi di kode.
- `client/enter-round.ts` — sketsa client devnet (wallet Phantom devnet).

## Deploy devnet
- Program ID (devnet, keypair program dibuat lokal, `declare_id!` sudah disinkronkan): `J4eWwt9oLQ9ZTGLaQrQWtuoJ8ivtA16GujWaRDsr7M2H`
- Build terverifikasi: `cargo build-sbf` sukses, `sol_direction_arena.so` 183 KB.
- Wallet deploy devnet: `CNUmPdqvGnHkkDuPWUVAodBtaykxjPZeBidMJsAHxima` — airdrop devnet kena rate limit IP bersama (saldo 0 SOL per 18 Des 2026), deploy onchain menunggu airdrop lolos: `solana program deploy program/target/deploy/sol_direction_arena.so --program-id <program-keypair> --url devnet`.
- Repo: https://github.com/musengxbt/sol-direction-arena · Demo: https://musengxbt.github.io/sol-direction-arena/ (GitHub Pages main/root)
Tidak ada transaksi mainnet/berbayar dalam MVP ini.

## Teks form submit Blitz v11
- **Project name:** SOL Direction Arena
- **One-liner (≤120 char):** 60-second SOL up/down prediction arena settled by MagicBlock VRF — provably fair, no house edge tricks.
- **Problem:** Prediction games biasanya settlement-nya dipercayakan ke server operator; pemain tidak bisa memverifikasi hasil tidak dimanipulasi.
- **What you built (MVP):** Arena web 60 detik (UP/DOWN, timer, skor, riwayat) + program Anchor Solana yang meminta randomness MagicBlock VRF dan settle ronde di callback terverifikasi.
- **How it works:** Pemain pilih UP/DOWN → `enter_round` request randomness ke oracle queue VRF → oracle fulfill dengan proof yang diverifikasi onchain → callback mengubah byte VRF jadi drift harga ronde → arah akhir dibandingkan pilihan pemain.
- **MagicBlock integration:** SolanaVrf via `ephemeral-vrf-sdk` (request-and-callback, DEFAULT_QUEUE devnet; siap DEFAULT_EPHEMERAL_QUEUE untuk Ephemeral Rollup tanpa ubah kode).
- **Tech stack:** Solana, Anchor/Rust, MagicBlock VRF, HTML/JS, TypeScript client.
- **Live demo URL:** https://musengxbt.github.io/sol-direction-arena/ · **GitHub:** https://github.com/musengxbt/sol-direction-arena · **Program ID devnet:** J4eWwt9oLQ9ZTGLaQrQWtuoJ8ivtA16GujWaRDsr7M2H · **Demo video:** rekam demo lokal ≤3 menit.
