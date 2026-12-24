use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};

declare_id!("FwDWiJdYETm68GDifzJeJ6mnQWBwBnm6mLXzVVXj4yiT");

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub maker: Pubkey,
    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,
    pub initial_a: u64,
    pub remaining_a: u64,
    pub total_b_wanted: u64,
    pub remaining_b: u64,
    pub expires_at: i64,
    pub bump: u8,
}

#[derive(Accounts)]
#[instruction(token_a_offered_amount:u64, token_b_wanted_amount:u64, expires_at:i64)]
pub struct MakeOffer<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow", maker.key().as_ref()],
        bump,
    )]
    pub escrow: Account<'info, Escrow>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = maker,
    )]
    pub maker_ata_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = maker,
        associated_token::mint = token_mint_a,
        associated_token::authority = escrow,
    )]
    pub vault: Account<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[program]
pub mod escrow {
    use super::*;

    pub fn make_offer(
        ctx: Context<MakeOffer>,
        token_a_offered_amount: u64,
        token_b_wanted_amount: u64,
        expires_at: i64,
    ) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow;
        escrow.maker = ctx.accounts.maker.key();
        escrow.token_mint_a = ctx.accounts.token_mint_a.key();
        escrow.token_mint_b = ctx.accounts.token_mint_b.key();
        escrow.initial_a = token_a_offered_amount;
        escrow.remaining_a = token_a_offered_amount;
        escrow.total_b_wanted = token_b_wanted_amount;
        escrow.remaining_b = token_b_wanted_amount;
        escrow.expires_at = expires_at;
        escrow.bump = ctx.bumps.escrow;

        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.key(),
            Transfer {
                from: ctx.accounts.maker_ata_a.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.maker.to_account_info(),
            },
        );
        token::transfer(transfer_ctx, token_a_offered_amount)?;
        Ok(())
    }
}
