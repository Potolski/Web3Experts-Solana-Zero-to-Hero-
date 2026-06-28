/**
 * Interact with the deployed `counter` program on devnet.
 *
 * Calls `initialize` (once, if the counter PDA does not exist yet) and then
 * `increment`, printing the transaction signatures and Solana Explorer links.
 *
 * Usage: node scripts/interact.js
 */
const fs = require("fs");
const crypto = require("crypto");
const {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionInstruction,
  sendAndConfirmTransaction,
} = require("@solana/web3.js");

const PROGRAM_ID = new PublicKey("2tgc8ELeuYUSEBMQhtPfUfAWUoaPBx1czdmukwpy7ooy");
const RPC = "https://api.devnet.solana.com";
const COUNTER_SEED = Buffer.from("counter");

// Anchor instruction discriminator = sha256("global:<name>")[0..8]
function discriminator(name) {
  return crypto.createHash("sha256").update(`global:${name}`).digest().subarray(0, 8);
}

function explorerTx(sig) {
  return `https://explorer.solana.com/tx/${sig}?cluster=devnet`;
}

async function main() {
  const secret = JSON.parse(fs.readFileSync(".secrets/deployer.json", "utf8"));
  const authority = Keypair.fromSecretKey(Uint8Array.from(secret));
  const connection = new Connection(RPC, "confirmed");

  const [counterPda] = PublicKey.findProgramAddressSync(
    [COUNTER_SEED, authority.publicKey.toBuffer()],
    PROGRAM_ID
  );

  console.log("Program ID  :", PROGRAM_ID.toBase58());
  console.log("Authority   :", authority.publicKey.toBase58());
  console.log("Counter PDA :", counterPda.toBase58());
  console.log("");

  // --- initialize (idempotent) ---
  const existing = await connection.getAccountInfo(counterPda);
  if (!existing) {
    const initIx = new TransactionInstruction({
      programId: PROGRAM_ID,
      keys: [
        { pubkey: counterPda, isSigner: false, isWritable: true },
        { pubkey: authority.publicKey, isSigner: true, isWritable: true },
        { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
      ],
      data: discriminator("initialize"),
    });
    const sig = await sendAndConfirmTransaction(
      connection,
      new Transaction().add(initIx),
      [authority]
    );
    console.log("initialize  :", sig);
    console.log("            ", explorerTx(sig));
  } else {
    console.log("initialize  : skipped (counter already exists)");
  }

  // --- increment ---
  const incIx = new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: counterPda, isSigner: false, isWritable: true },
      { pubkey: authority.publicKey, isSigner: true, isWritable: false },
    ],
    data: discriminator("increment"),
  });
  const incSig = await sendAndConfirmTransaction(
    connection,
    new Transaction().add(incIx),
    [authority]
  );
  console.log("increment   :", incSig);
  console.log("            ", explorerTx(incSig));

  // --- read back the on-chain value ---
  // Account layout: 8 (disc) + 32 (authority) + 8 (count u64 LE) + 1 (bump)
  const acc = await connection.getAccountInfo(counterPda);
  const count = acc.data.readBigUInt64LE(8 + 32);
  console.log("");
  console.log("Counter value:", count.toString());
}

main()
  .then(() => process.exit(0))
  .catch((err) => {
    console.error(err);
    process.exit(1);
  });
