//! Runs the built program (target/deploy/counter.so) in LiteSVM, a local Solana VM.
//! Build it first with `anchor build`.

use crate::ID as PROGRAM_ID;
use anchor_lang::{AccountDeserialize, InstructionData};
use litesvm::LiteSVM;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    system_program,
    transaction::Transaction,
};

const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

fn start() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let program_bytes = include_bytes!("../../../target/deploy/counter.so");
    svm.add_program(PROGRAM_ID, program_bytes);
    let owner = Keypair::new();
    svm.airdrop(&owner.pubkey(), 10 * LAMPORTS_PER_SOL).unwrap();
    (svm, owner)
}

fn entry_address(owner: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"journal_entry", owner.as_ref()], &PROGRAM_ID).0
}

fn create_ix(owner: &Pubkey, entry: &Pubkey, title: &str, message: &str) -> Instruction {
    let data = crate::instruction::CreateEntry {
        title: title.to_string(),
        message: message.to_string(),
    };
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*entry, false),
            AccountMeta::new(*owner, true),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: data.data(),
    }
}

fn update_ix(owner: &Pubkey, entry: &Pubkey, title: &str, message: &str) -> Instruction {
    let data = crate::instruction::UpdateEntry {
        title: title.to_string(),
        message: message.to_string(),
    };
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![AccountMeta::new(*entry, false), AccountMeta::new(*owner, true)],
        data: data.data(),
    }
}

fn delete_ix(owner: &Pubkey, entry: &Pubkey) -> Instruction {
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![AccountMeta::new(*entry, false), AccountMeta::new(*owner, true)],
        data: crate::instruction::DeleteEntry {}.data(),
    }
}

fn send(svm: &mut LiteSVM, signer: &Keypair, ix: Instruction) -> bool {
    // a fresh blockhash each time, so two identical transactions are not rejected as duplicates
    svm.expire_blockhash();
    let tx = Transaction::new_signed_with_payer(&[ix], Some(&signer.pubkey()), &[signer], svm.latest_blockhash());
    svm.send_transaction(tx).is_ok()
}

fn read_entry(svm: &LiteSVM, entry: &Pubkey) -> crate::JournalEntryState {
    let account = svm.get_account(entry).unwrap();
    crate::JournalEntryState::try_deserialize(&mut account.data.as_slice()).unwrap()
}

#[test]
fn create_update_and_delete_an_entry() {
    let (mut svm, owner) = start();
    let entry = entry_address(&owner.pubkey());

    assert!(send(&mut svm, &owner, create_ix(&owner.pubkey(), &entry, "day one", "hello chain")));
    let stored = read_entry(&svm, &entry);
    assert_eq!(stored.owner, owner.pubkey());
    assert_eq!((stored.title.as_str(), stored.message.as_str()), ("day one", "hello chain"));

    // changing the title keeps the same address, because the seeds do not include it
    assert!(send(&mut svm, &owner, update_ix(&owner.pubkey(), &entry, "day two", "edited")));
    let stored = read_entry(&svm, &entry);
    assert_eq!((stored.title.as_str(), stored.message.as_str()), ("day two", "edited"));

    // deleting closes the account and refunds its rent to the owner
    let rent = svm.get_account(&entry).unwrap().lamports;
    let before = svm.get_balance(&owner.pubkey()).unwrap();
    assert!(send(&mut svm, &owner, delete_ix(&owner.pubkey(), &entry)));
    let after = svm.get_balance(&owner.pubkey()).unwrap();
    assert!(svm.get_account(&entry).map_or(true, |account| account.lamports == 0));
    assert!(after > before && after <= before + rent);
}

#[test]
fn a_wallet_has_one_entry() {
    let (mut svm, owner) = start();
    let entry = entry_address(&owner.pubkey());
    assert!(send(&mut svm, &owner, create_ix(&owner.pubkey(), &entry, "first", "one")));
    assert!(!send(&mut svm, &owner, create_ix(&owner.pubkey(), &entry, "second", "two")));
}

#[test]
fn nobody_else_can_edit_or_delete_your_entry() {
    let (mut svm, owner) = start();
    let entry = entry_address(&owner.pubkey());
    assert!(send(&mut svm, &owner, create_ix(&owner.pubkey(), &entry, "mine", "private")));

    let stranger = Keypair::new();
    svm.airdrop(&stranger.pubkey(), LAMPORTS_PER_SOL).unwrap();
    assert!(!send(&mut svm, &stranger, update_ix(&stranger.pubkey(), &entry, "yours", "now")));
    assert!(!send(&mut svm, &stranger, delete_ix(&stranger.pubkey(), &entry)));
    assert_eq!(read_entry(&svm, &entry).title, "mine");
}

#[test]
fn titles_and_messages_over_their_limits_are_rejected() {
    let (mut svm, owner) = start();
    let entry = entry_address(&owner.pubkey());
    let long_title = "t".repeat(crate::TITLE_MAX + 1);
    let long_message = "m".repeat(crate::MESSAGE_MAX + 1);

    // a 33-byte title with a short message would fit in the account, so this needs the explicit check
    assert!(!send(&mut svm, &owner, create_ix(&owner.pubkey(), &entry, &long_title, "short")));
    assert!(send(&mut svm, &owner, create_ix(&owner.pubkey(), &entry, "ok", "short")));
    assert!(!send(&mut svm, &owner, update_ix(&owner.pubkey(), &entry, &long_title, "short")));
    assert!(!send(&mut svm, &owner, update_ix(&owner.pubkey(), &entry, "ok", &long_message)));

    // the exact limits are allowed
    let full_title = "t".repeat(crate::TITLE_MAX);
    let full_message = "m".repeat(crate::MESSAGE_MAX);
    assert!(send(&mut svm, &owner, update_ix(&owner.pubkey(), &entry, &full_title, &full_message)));
    assert_eq!(read_entry(&svm, &entry).title, full_title);
}
