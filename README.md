# Solana Counter — Web3Experts: Solana Zero to Hero #2

Programa [Anchor](https://www.anchor-lang.com/) que implementa um **contador
(counter)** on-chain com duas instruções — `initialize` e `increment` —, com
teste automatizado e deploy na **devnet**.

Bounty: workshop *"Solana Zero to Hero #2: On-chain na Prática"* (Kaue / Web3Experts).

## Submission

| Item | Valor |
| --- | --- |
| **Program ID (devnet)** | `2tgc8ELeuYUSEBMQhtPfUfAWUoaPBx1czdmukwpy7ooy` |
| **Programa no Explorer** | https://explorer.solana.com/address/2tgc8ELeuYUSEBMQhtPfUfAWUoaPBx1czdmukwpy7ooy?cluster=devnet |
| **Tx do deploy** | https://explorer.solana.com/tx/GGECi1CBK5TtvBfT9cCpTWW7zoM3rEwvaFmhakbY37vEWJ25EWNBfyJhLyDpQPsVMMn23D6AoN2iYpr7NvGjrKu?cluster=devnet |
| **Tx do `initialize`** | https://explorer.solana.com/tx/4oTfxHdk379awoNX4kbuXgULoRVvMKf6sHZQmjyQg41kEBmyZowmpr6un9gQiqBXF5nv8mrL9s8rP84GVba9KNRy?cluster=devnet |
| **Tx do `increment`** | https://explorer.solana.com/tx/4D3iWj9aqsX7pZDDSJpr51RzNVUQ1S8ubMfsdZmg5tZhMK9THSLnn7rqFGrtXFerr52SLVFvWWbDRxqZ3umpzKzx?cluster=devnet |

## Como funciona

O estado fica numa conta **PDA** derivada de `["counter", authority]`, então cada
carteira possui exatamente um contador e o cliente não precisa gerenciar keypairs.

- **`initialize`** — cria a PDA, grava `authority` e zera `count`.
- **`increment`** — soma 1 em `count` (com `checked_add`), exigindo a assinatura
  da `authority` dona do contador (`has_one = authority`).

```
programs/counter/src/
├── lib.rs                    # declare_id! + módulo #[program]
├── state.rs                  # conta Counter { authority, count, bump }
├── constants.rs              # COUNTER_SEED
├── error.rs                  # CounterError::Overflow
└── instructions/
    ├── initialize.rs
    └── increment.rs
programs/counter/tests/
└── test_initialize.rs        # teste litesvm: initialize -> increment
scripts/
└── interact.js               # chama initialize + increment na devnet
```

## Build e teste

```bash
anchor build
cargo test -p counter        # valida o fluxo initialize -> increment (litesvm)
```

O teste carrega o `.so` compilado num `LiteSVM`, executa `initialize`, confere
`count == 0`, executa `increment` e confere `count == 1`.

## Deploy (devnet)

```bash
solana program deploy target/deploy/counter.so \
  --program-id target/deploy/counter-keypair.json \
  --url https://api.devnet.solana.com
```

## Interagir com o programa deployado

```bash
node scripts/interact.js
```

Saída (devnet):

```
initialize  : 4oTfxHdk37...GVba9KNRy
increment   : 4D3iWj9aqs...3umpzKzx
Counter value: 1
```

## Ambiente

- solana-cli 3.1.12 (Agave)
- anchor-cli 1.0.0
- anchor-lang 1.x / Rust (BPF via platform-tools)
- @solana/web3.js 1.98.x (script de interação)
