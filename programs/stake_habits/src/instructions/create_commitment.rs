use anchor_lang::prelude::*;

use crate::Commitment;

#[derive(Accounts)]
#[instruction(commitment_id: u64)]
pub struct CreateCommitment<'info>{
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer=user,
        space= Commitment::INIT_SPACE,
        seeds=[b"commitment", user.key().as_ref(), commitment_id.to_le_bytes().as_ref()],
        bump
    )]
    pub escrow_pda: Account<'info, Commitment>,

    pub on_fail_transfer_account: SystemAccount<'info>,

    pub system_program: Program<'info, System>
}

pub fn create_commitment(ctx: Context<CreateCommitment>, 
    _commitment_id: u64,
    stake_amount: u64,
    require_checkins: u64,
    start_time: i64,
    end_time: i64,
    _total_days: u64
  ) -> Result<()>{
    let user = ctx.accounts.user.key();
    // let start_time = Clock::get()?.unix_timestamp;
    // let end_time  = start_time.checked_add(total_days.checked_mul(24)
    // .ok_or(Error()) as i64)?;

    let on_fail_transfer_account = ctx.accounts.on_fail_transfer_account.key();
    ctx.accounts.escrow_pda.set_inner(Commitment {
         user,
         stake_amount, 
         start_time,  
         end_time, 
         last_checkin_time: Clock::get()?.unix_timestamp, 
         require_checkins, 
         completed_checkins: 0, 
         on_fail_transfer_account, 
         status: crate::CommitmentStatus::Created, 
        });

        Ok(())

}