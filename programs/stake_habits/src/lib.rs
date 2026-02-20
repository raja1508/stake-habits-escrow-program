pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("9TXqZzyFdMh2ZDYAJSBeY1cGorQBMqdj3RUyNbAwqy5Q");

#[program]
pub mod stake_habits {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handler(ctx)
    }
}
