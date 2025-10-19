use anchor_lang::prelude::*;
use anchor_spl::{
  associated_token::AssociatedToken, token::{transfer, Mint, Token, TokenAccount, Transfer}, token_2022::SetAuthorityBumps, token_interface::TokenInterface
}; 
use anchor_lang::{
  Discriminator,
  solana_program::sysvar::instructions::{
      ID as INSTRUCTIONS_SYSVAR_ID,
      load_instruction_at_checked
  }
};
 
declare_id!("ABobpDQGF6Jdr1Wr8DmKAxoQtbpDhdnB9pykC6p7dFQq");
 
#[program]
pub mod blueshift_anchor_flash_loan {
  use super::*;
 
  pub fn borrow(ctx: Context<Loan>, borrow_amount: u64) -> Result<()> {
    // borrow logic...
    
    Ok(())
  }
 
  pub fn repay(ctx: Context<Loan>) -> Result<()> {
    // repay logic...
 
    Ok(())
  }
}
 
#[derive(Accounts)]
pub struct Loan<'info> {
  #[account(mut)]
  pub borrower : Signer<'info>,

  #[account(
    seeds = [b"protocol".as_ref()],
    bump,
  )]
  pub protocol : SystemAccount<'info>,

  pub mint : Account<'info, Mint>,
  
  #[account(
    init_if_needed, 
    payer = borrower,
    associated_token::mint = mint,
    associated_token::authority = borrower
  )]
  pub borrower_ata : Account<'info, TokenAccount>,

  #[account(
    mut,
    associated_token::mint = mint,
    associated_token::authority = protocol, 
    )]
  protocol_ata : Account<'info, TokenAccount>,

  #[account(address = INSTRUCTIONS_SYSVAR_ID)]
  instructions : UncheckedAccount<'info>,

  pub token_program : Program<'info, Token>,
  pub system_program : Program<'info, System>,
  pub associated_token_program : Program<'info, AssociatedToken>
}
//borrower, mint, mint_ata, protocol(pda), token, sys, asstp, borrower_ata, instructions
 
#[error_code]
pub enum ProtocolError {
    #[msg("Invalid instruction")]
    InvalidIx,
    #[msg("Invalid instruction index")]
    InvalidInstructionIndex,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Not enough funds")]
    NotEnoughFunds,
    #[msg("Program Mismatch")]
    ProgramMismatch,
    #[msg("Invalid program")]
    InvalidProgram,
    #[msg("Invalid borrower ATA")]
    InvalidBorrowerAta,
    #[msg("Invalid protocol ATA")]
    InvalidProtocolAta,
    #[msg("Missing repay instruction")]
    MissingRepayIx,
    #[msg("Missing borrow instruction")]
    MissingBorrowIx,
    #[msg("Overflow")]
    Overflow,
}