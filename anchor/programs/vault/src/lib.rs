// Fix: `#![...]` is the inner-crate attribute syntax; `#1[...]` is invalid and prevents compilation.
#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

declare_id!("BCvGiMVtUHoeL8iJ7Hj7PuARpxX1XeQA4MsjDmmYT4FF");

#[program]
pub mod counter {
    use super::*;

    // instruction called to create_entry
    pub fn create_entry(ctx: Context<CreateEntry>, title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        // Fix: Signer exposes `key()` (Pubkey), not a `.key` field.
        journal_entry.owner = ctx.accounts.owner.key();
        journal_entry.title = title;
        journal_entry.message = message;
        Ok(())
    }
    // instruction called to update_entry
    pub fn update_entry(ctx: Context<UpdateEntry>, title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.title = title;
        journal_entry.message = message;
        Ok(())
    }
    // instruction called to delete_entry
    // Fix: removed unused `title` arg — PDA no longer depends on title, so it was dead input.
    // Fix: empty body is correct here — `close = owner` on DeleteEntry handles account closure and rent return.
    pub fn delete_entry(_ctx: Context<DeleteEntry>) -> Result<()> {
        Ok(())
    }
}

// instruction to create a new journal entry
#[derive(Accounts)]
pub struct CreateEntry<'info> {
    #[account(
        init,
        // Fix: use stable PDA seeds (constant prefix + owner) instead of title.
        // Title in seeds broke update/delete when title changed; this gives one entry per owner.
        // For multiple entries per owner, add a stable entry_id (e.g. u64 counter) to seeds instead.
        seeds = [b"journal_entry", owner.key().as_ref()],
        bump,
        // Fix: removed duplicate `payer = owner` — Anchor only needs it once.
        payer = owner,
        space = 8 + JournalEntryState::INIT_SPACE,
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}
// instruction to update a journal entry
#[derive(Accounts)]
pub struct UpdateEntry<'info> {
    #[account(
        mut,
        seeds = [b"journal_entry", owner.key().as_ref()],
        bump,
        // Fix: removed unnecessary `realloc` — InitSpace + max_len already fixes account size.
        // Fix: enforce stored owner matches signer so only the entry owner can update.
        has_one = owner,
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

// instruction to delete a journal entry
#[derive(Accounts)]
pub struct DeleteEntry<'info> {
    #[account(
        mut,
        seeds = [b"journal_entry", owner.key().as_ref()],
        bump,
        // Fix: enforce stored owner matches signer so only the entry owner can delete.
        has_one = owner,
        close = owner,
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct JournalEntryState {
    pub owner: Pubkey,
    #[max_len(32)]
    pub title: String,
    #[max_len(1000)]
    // Fix: Rust type names are case-sensitive; `String` not `string`.
    pub message: String,
}
