use anchor_lang::prelude:: *;

#[derive(Clone, AnchorDeserialize, AnchorSerialize,PartialEq, Eq, InitSpace)]
pub enum CommitmentStatus {
    Created,
    Active,
    Ended,
    Resolved
}

#[account]
#[derive(InitSpace)]
pub struct Commitment{
    pub user: Pubkey,
    pub stake_amount: u64,
    pub start_time: i64,
    pub end_time: i64,
    pub last_checkin_time: i64,
    pub require_checkins: u64,
    pub completed_checkins: u64,
    pub on_fail_transfer_account: Pubkey,
    pub status: CommitmentStatus
}