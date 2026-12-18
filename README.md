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
  SolanaVrf (`ephemeral-vrf-sdk` 0.3.0, `DEFAULT_QUEUE` devnet;
  `DEFAULT_EPHEMERAL_QUEUE` bila didelegasikan ke Ephemeral Rollup),
  `callback_settle_round` (hanya signer VRF program) mengubah byte randomness
  jadi drift -2%..+2% dan menentukan menang/kalah.
  Pola diadaptasi dari contoh resmi magicblock-labs/solana-vrf (roll-dice),
  dengan atribusi di kode.
- `client/enter-round.ts` — sketsa client devnet (wallet Phantom devnet).

## Deploy devnet (langkah berikutnya, butuh wallet devnet)
`anchor build && anchor keys sync && anchor deploy --provider.cluster devnet`
lalu isi program ID di `declare_id!` dan hubungkan client. Tidak ada transaksi
mainnet/berbayar dalam MVP ini.

## Teks form submit Blitz v11
- **Project name:** SOL Direction Arena
- **One-liner (≤120 char):** 60-second SOL up/down prediction arena settled by MagicBlock VRF — provably fair, no house edge tricks.
- **Problem:** Prediction games biasanya settlement-nya dipercayakan ke server operator; pemain tidak bisa memverifikasi hasil tidak dimanipulasi.
- **What you built (MVP):** Arena web 60 detik (UP/DOWN, timer, skor, riwayat) + program Anchor Solana yang meminta randomness MagicBlock VRF dan settle ronde di callback terverifikasi.
- **How it works:** Pemain pilih UP/DOWN → `enter_round` request randomness ke oracle queue VRF → oracle fulfill dengan proof yang diverifikasi onchain → callback mengubah byte VRF jadi drift harga ronde → arah akhir dibandingkan pilihan pemain.
- **MagicBlock integration:** SolanaVrf via `ephemeral-vrf-sdk` (request-and-callback, DEFAULT_QUEUE devnet; siap DEFAULT_EPHEMERAL_QUEUE untuk Ephemeral Rollup tanpa ubah kode).
- **Tech stack:** Solana, Anchor/Rust, MagicBlock VRF, HTML/JS, TypeScript client.
- **Live demo URL:** (isi setelah deploy hosting statis) · **GitHub:** (isi setelah push) · **Demo video:** rekam demo lokal ≤3 menit.
