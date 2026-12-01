#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

declare_id!("BCvGiMVtUHoeL8iJ7Hj7PuARpxX1XeQA4MsjDmmYT4FF");

/// Byte limits, matching the form in app/components/journal-card.tsx
pub const TITLE_MAX: usize = 32;
pub const MESSAGE_MAX: usize = 1000;

#[program]
pub mod counter {
    use super::*;

    // instruction called to create_entry
    pub fn create_entry(ctx: Context<CreateEntry>, title: String, message: String) -> Result<()> {
        check_lengths(&title, &message)?;
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.owner = ctx.accounts.owner.key();
        journal_entry.title = title;
        journal_entry.message = message;
        Ok(())
    }
    // instruction called to update_entry
    pub fn update_entry(ctx: Context<UpdateEntry>, title: String, message: String) -> Result<()> {
        check_lengths(&title, &message)?;
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.title = title;
        journal_entry.message = message;
        Ok(())
    }
    // instruction called to delete_entry
    // the body is empty on purpose: `close = owner` on DeleteEntry closes the account and refunds its rent
    pub fn delete_entry(_ctx: Context<DeleteEntry>) -> Result<()> {
        Ok(())
    }
}

/// max_len only sizes the account as a whole, so a 40-byte title with a short message
/// would still fit; each field is checked here instead.
fn check_lengths(title: &str, message: &str) -> Result<()> {
    require!(title.len() <= TITLE_MAX, JournalError::TitleTooLong);
    require!(message.len() <= MESSAGE_MAX, JournalError::MessageTooLong);
    Ok(())
}

#[error_code]
pub enum JournalError {
    #[msg("Title is longer than 32 bytes")]
    TitleTooLong,
    #[msg("Message is longer than 1000 bytes")]
    MessageTooLong,
}

// instruction to create a new journal entry
#[derive(Accounts)]
pub struct CreateEntry<'info> {
    #[account(
        init,
        // one entry per owner: the address comes from the owner only, so editing the title keeps it.
        // For several entries per owner, add a stable entry id (e.g. a u64 counter) to the seeds.
        seeds = [b"journal_entry", owner.key().as_ref()],
        bump,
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
        // the account is already sized for the longest title and message, so no realloc is needed.
        // has_one: the owner stored in the entry must be the signer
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
        // has_one: the owner stored in the entry must be the signer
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
    #[max_len(TITLE_MAX)]
    pub title: String,
    #[max_len(MESSAGE_MAX)]
    pub message: String,
}

#[cfg(test)]
mod tests;
