use {
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, AccountDeserialize,
        InstructionData, ToAccountMetas,
    },
    counter::state::Counter,
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const COUNTER_SEED: &[u8] = b"counter";

/// Validates the full `initialize` -> `increment` flow against the compiled
/// program running inside LiteSVM.
#[test]
fn test_initialize_then_increment() {
    let program_id = counter::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/counter.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let (counter_pda, _bump) =
        Pubkey::find_program_address(&[COUNTER_SEED, payer.pubkey().as_ref()], &program_id);

    // ----- initialize -----
    let init_ix = Instruction::new_with_bytes(
        program_id,
        &counter::instruction::Initialize {}.data(),
        counter::accounts::Initialize {
            counter: counter_pda,
            authority: payer.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
    );
    send(&mut svm, &payer, init_ix);

    let state = load_counter(&svm, &counter_pda);
    assert_eq!(state.count, 0, "counter should start at 0");
    assert_eq!(state.authority, payer.pubkey(), "authority must be set");

    // ----- increment -----
    let inc_ix = Instruction::new_with_bytes(
        program_id,
        &counter::instruction::Increment {}.data(),
        counter::accounts::Increment {
            counter: counter_pda,
            authority: payer.pubkey(),
        }
        .to_account_metas(None),
    );
    send(&mut svm, &payer, inc_ix);

    let state = load_counter(&svm, &counter_pda);
    assert_eq!(state.count, 1, "counter should be 1 after one increment");
}

fn send(svm: &mut LiteSVM, payer: &Keypair, ix: Instruction) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer]).unwrap();
    svm.send_transaction(tx).unwrap();
}

fn load_counter(svm: &LiteSVM, pda: &Pubkey) -> Counter {
    let account = svm.get_account(pda).expect("counter account must exist");
    let mut data = account.data.as_slice();
    Counter::try_deserialize(&mut data).expect("counter must deserialize")
}
