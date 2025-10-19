use anchor_lang::prelude::*;
use anchor_spl::{
  token::{Token, TokenAccount, Mint, Transfer, transfer}, 
  associated_token::AssociatedToken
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
pub struct Loan<> {
  // loan accounts...
}
 
#[error_code]
pub enum ProtocolError {
  
}