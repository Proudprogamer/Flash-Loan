use anchor_lang::prelude::*;
use anchor_spl::{
  associated_token::AssociatedToken, token::{transfer, Mint, Token, TokenAccount, Transfer}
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
  use anchor_lang::prelude::sysvar::instructions::load_current_index_checked;
use anchor_spl::token_2022::spl_token_2022::extension::cpi_guard::CpiGuard;

use super::*;
 
  pub fn borrow(ctx: Context<Loan>, borrow_amount: u64) -> Result<()> {
    
    require!(borrow_amount > 0, ProtocolError::InvalidAmount);

    let seeds = &[
        b"protocol".as_ref(),
        &[ctx.bumps.protocol]
    ];
    let signer_seeds = &[&seeds[..]];
    
    transfer(
        CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
         Transfer {
            from : ctx.accounts.protocol_ata.to_account_info(),
            to : ctx.accounts.borrower_ata.to_account_info(),
            authority : ctx.accounts.protocol.to_account_info(),
         },
         signer_seeds,  
        ),
        borrow_amount
    )?;

    //now we perform the instruction introspection

    let ixns = ctx.accounts.instructions.to_account_info();

    let indx = load_current_index_checked(&ctx.accounts.instructions)?;

    //the borrow ins has to be the first ins
    require_eq!(indx, 0, ProtocolError::InvalidIx);

    //after we checked the borrow ins, now we need to check if the instructions contain a repay ins
    // so we get the len of all the ins, and access the last ins, in this case, repay
    
    let instruction_sysvar = ixns.try_borrow_data()?;
    let len = u16::from_le_bytes(instruction_sysvar[0..2].try_into().unwrap());

    if let Ok(repay_in) = load_instruction_at_checked(len as usize -1, &ixns) {

        //now we check if the instruction's program id is same as our current prog id or not
        require_keys_eq!(repay_in.program_id, ID, ProtocolError::InvalidProgram);

        //now we check if the discriminator of both the ins is same or not
        require!(repay_in.data[0..8].eq(instruction::Repay::DISCRIMINATOR), ProtocolError::InvalidIx);

        //now we check the key of the borrower ata
        require_keys_eq!(repay_in.accounts.get(3).ok_or(ProtocolError::InvalidBorrowerAta)?.pubkey, ctx.accounts.borrower_ata.key(), ProtocolError::InvalidBorrowerAta);

        //now we check the key of the protocol ata
        require_keys_eq!(repay_in.accounts.get(4).ok_or(ProtocolError::InvalidProtocolAta)?.pubkey, ctx.accounts.protocol_ata.key(), ProtocolError::InvalidProtocolAta);

    }
    else
    {
        return Err(ProtocolError::MissingRepayIx.into());
    }

    Ok(())
  }
 
  pub fn repay(ctx: Context<Loan>) -> Result<()> {
    
    let mut amount_borrowed:u64;

    let ixns = ctx.accounts.instructions.to_account_info();

    if let Ok(borrow_in) = load_instruction_at_checked(0, &ixns){
        amount_borrowed = u64::from_le_bytes(borrow_in.data[8..16].try_into().unwrap());
    }
    else {
        return Err(ProtocolError::MissingBorrowIx.into());
    }
    //here we are calculating the fees (aka interest)
    let fee = (amount_borrowed as u128).checked_mul(500).unwrap().checked_div(10_000).ok_or(ProtocolError::Overflow)? as u64;
    amount_borrowed = amount_borrowed.checked_add(fee).ok_or(ProtocolError::Overflow)?;

    transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer { 
                from: ctx.accounts.borrower_ata.to_account_info(),
                to: ctx.accounts.protocol_ata.to_account_info(),
                authority: ctx.accounts.borrower.to_account_info()
            }
        ),
        amount_borrowed
    )?;
 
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