use {
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, AccountDeserialize,
        InstructionData, ToAccountMetas,
    },
    counter::state::Counter,
    litesvm::{types::TransactionResult, LiteSVM},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const COUNTER_SEED: &[u8] = b"counter";

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

/// Spin up a LiteSVM with the compiled program loaded and a funded payer.
fn setup() -> (LiteSVM, Keypair, Pubkey) {
    let program_id = counter::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/counter.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, payer, program_id)
}

fn counter_pda(program_id: &Pubkey, authority: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[COUNTER_SEED, authority.as_ref()], program_id).0
}

fn initialize_ix(program_id: Pubkey, counter: Pubkey, authority: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &counter::instruction::Initialize {}.data(),
        counter::accounts::Initialize {
            counter,
            authority,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn increment_ix(program_id: Pubkey, counter: Pubkey, authority: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &counter::instruction::Increment {}.data(),
        counter::accounts::Increment { counter, authority }.to_account_metas(None),
    )
}

/// Send a single-instruction transaction signed (and paid) by `signer`.
/// Expires the blockhash first so repeated identical instructions produce
/// distinct signatures instead of "already processed" duplicates.
fn send(svm: &mut LiteSVM, signer: &Keypair, ix: Instruction) -> TransactionResult {
    svm.expire_blockhash();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&signer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[signer]).unwrap();
    svm.send_transaction(tx)
}

fn load_counter(svm: &LiteSVM, pda: &Pubkey) -> Counter {
    let account = svm.get_account(pda).expect("counter account must exist");
    let mut data = account.data.as_slice();
    Counter::try_deserialize(&mut data).expect("counter must deserialize")
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

/// Happy path: initialize sets count to 0, one increment brings it to 1.
#[test]
fn test_initialize_then_increment() {
    let (mut svm, payer, program_id) = setup();
    let pda = counter_pda(&program_id, &payer.pubkey());

    send(&mut svm, &payer, initialize_ix(program_id, pda, payer.pubkey())).unwrap();
    let state = load_counter(&svm, &pda);
    assert_eq!(state.count, 0, "counter should start at 0");
    assert_eq!(state.authority, payer.pubkey(), "authority must be set");

    send(&mut svm, &payer, increment_ix(program_id, pda, payer.pubkey())).unwrap();
    assert_eq!(load_counter(&svm, &pda).count, 1, "count should be 1");
}

/// Many increments accumulate correctly.
#[test]
fn test_multiple_increments() {
    let (mut svm, payer, program_id) = setup();
    let pda = counter_pda(&program_id, &payer.pubkey());

    send(&mut svm, &payer, initialize_ix(program_id, pda, payer.pubkey())).unwrap();
    for _ in 0..5 {
        send(&mut svm, &payer, increment_ix(program_id, pda, payer.pubkey())).unwrap();
    }
    assert_eq!(load_counter(&svm, &pda).count, 5, "count should be 5");
}

/// Incrementing before initialize must fail (the PDA does not exist yet).
#[test]
fn test_increment_without_initialize_fails() {
    let (mut svm, payer, program_id) = setup();
    let pda = counter_pda(&program_id, &payer.pubkey());

    let res = send(&mut svm, &payer, increment_ix(program_id, pda, payer.pubkey()));
    assert!(res.is_err(), "increment on a non-existent counter must fail");
}

/// Initializing the same counter twice must fail (account already in use).
#[test]
fn test_initialize_twice_fails() {
    let (mut svm, payer, program_id) = setup();
    let pda = counter_pda(&program_id, &payer.pubkey());

    send(&mut svm, &payer, initialize_ix(program_id, pda, payer.pubkey())).unwrap();
    let res = send(&mut svm, &payer, initialize_ix(program_id, pda, payer.pubkey()));
    assert!(res.is_err(), "re-initializing an existing counter must fail");
}

/// A different signer cannot increment someone else's counter: the seeds are
/// bound to the signing authority, so the PDA no longer matches.
#[test]
fn test_increment_with_wrong_authority_fails() {
    let (mut svm, payer, program_id) = setup();
    let pda = counter_pda(&program_id, &payer.pubkey());
    send(&mut svm, &payer, initialize_ix(program_id, pda, payer.pubkey())).unwrap();

    let attacker = Keypair::new();
    svm.airdrop(&attacker.pubkey(), 1_000_000_000).unwrap();

    // attacker signs but targets the victim's counter PDA
    let res = send(
        &mut svm,
        &attacker,
        increment_ix(program_id, pda, attacker.pubkey()),
    );
    assert!(res.is_err(), "wrong authority must not increment");
    assert_eq!(
        load_counter(&svm, &pda).count,
        0,
        "victim's counter must be untouched"
    );
}
