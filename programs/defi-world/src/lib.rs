use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("DfWrld11111111111111111111111111111111111");

/// LTV Ratio: 50% (담보의 50%까지 대출 가능)
pub const LTV_RATIO: u64 = 50;
/// Collateral price in USDC (1 DECIPHER = 0.5 USDC for demo)
pub const COLLATERAL_PRICE: u64 = 500_000; // 0.5 USDC (6 decimals)
/// USDC decimals
pub const USDC_DECIMALS: u64 = 1_000_000;

#[program]
pub mod defi_world {
    use super::*;

    /// Initialize the lending pool
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.admin = ctx.accounts.admin.key();
        pool.collateral_mint = ctx.accounts.collateral_mint.key();
        pool.usdc_mint = ctx.accounts.usdc_mint.key();
        pool.collateral_vault = ctx.accounts.collateral_vault.key();
        pool.usdc_vault = ctx.accounts.usdc_vault.key();
        pool.total_collateral = 0;
        pool.total_borrowed = 0;
        pool.bump = ctx.bumps.pool;

        emit!(PoolInitialized {
            admin: pool.admin,
            collateral_mint: pool.collateral_mint,
            usdc_mint: pool.usdc_mint,
        });

        Ok(())
    }

    /// Deposit collateral (DECIPHER tokens)
    pub fn deposit_collateral(ctx: Context<DepositCollateral>, amount: u64) -> Result<()> {
        require!(amount > 0, LendingError::ZeroAmount);

        // Transfer collateral from user to vault
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_collateral_account.to_account_info(),
            to: ctx.accounts.collateral_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
        );
        token::transfer(cpi_ctx, amount)?;

        // Update user position
        let position = &mut ctx.accounts.position;
        position.owner = ctx.accounts.user.key();
        position.collateral_amount = position.collateral_amount.checked_add(amount)
            .ok_or(LendingError::Overflow)?;

        // Update pool state
        let pool = &mut ctx.accounts.pool;
        pool.total_collateral = pool.total_collateral.checked_add(amount)
            .ok_or(LendingError::Overflow)?;

        emit!(CollateralDeposited {
            user: ctx.accounts.user.key(),
            amount,
            total_collateral: position.collateral_amount,
        });

        Ok(())
    }

    /// Borrow USDC against collateral
    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        require!(amount > 0, LendingError::ZeroAmount);

        let position = &ctx.accounts.position;

        // Calculate max borrowable amount
        // max_borrow = collateral_amount * COLLATERAL_PRICE * LTV_RATIO / 100 / USDC_DECIMALS
        let collateral_value_usdc = position.collateral_amount
            .checked_mul(COLLATERAL_PRICE)
            .ok_or(LendingError::Overflow)?
            / USDC_DECIMALS;

        let max_borrow = collateral_value_usdc
            .checked_mul(LTV_RATIO)
            .ok_or(LendingError::Overflow)?
            / 100;

        let new_borrowed = position.borrowed_amount
            .checked_add(amount)
            .ok_or(LendingError::Overflow)?;

        require!(new_borrowed <= max_borrow, LendingError::ExceedsLTV);

        // Transfer USDC from vault to user
        let collateral_mint_key = ctx.accounts.pool.collateral_mint;
        let seeds = &[
            b"pool",
            collateral_mint_key.as_ref(),
            &[ctx.accounts.pool.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.usdc_vault.to_account_info(),
            to: ctx.accounts.user_usdc_account.to_account_info(),
            authority: ctx.accounts.pool.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        );
        token::transfer(cpi_ctx, amount)?;

        // Update position
        let position = &mut ctx.accounts.position;
        position.borrowed_amount = new_borrowed;

        // Update pool state
        let pool = &mut ctx.accounts.pool;
        pool.total_borrowed = pool.total_borrowed.checked_add(amount)
            .ok_or(LendingError::Overflow)?;

        emit!(Borrowed {
            user: ctx.accounts.user.key(),
            amount,
            total_borrowed: position.borrowed_amount,
        });

        Ok(())
    }

    /// Repay borrowed USDC
    pub fn repay(ctx: Context<Repay>, amount: u64) -> Result<()> {
        require!(amount > 0, LendingError::ZeroAmount);

        let position = &ctx.accounts.position;
        let repay_amount = std::cmp::min(amount, position.borrowed_amount);

        require!(repay_amount > 0, LendingError::NothingToRepay);

        // Transfer USDC from user to vault
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_usdc_account.to_account_info(),
            to: ctx.accounts.usdc_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
        );
        token::transfer(cpi_ctx, repay_amount)?;

        // Update position
        let position = &mut ctx.accounts.position;
        position.borrowed_amount = position.borrowed_amount.saturating_sub(repay_amount);

        // Update pool state
        let pool = &mut ctx.accounts.pool;
        pool.total_borrowed = pool.total_borrowed.saturating_sub(repay_amount);

        emit!(Repaid {
            user: ctx.accounts.user.key(),
            amount: repay_amount,
            remaining_debt: position.borrowed_amount,
        });

        Ok(())
    }

    /// Withdraw collateral (only if no outstanding debt or within LTV)
    pub fn withdraw_collateral(ctx: Context<WithdrawCollateral>, amount: u64) -> Result<()> {
        require!(amount > 0, LendingError::ZeroAmount);

        let position = &ctx.accounts.position;
        require!(amount <= position.collateral_amount, LendingError::InsufficientCollateral);

        // Calculate remaining collateral value after withdrawal
        let remaining_collateral = position.collateral_amount
            .checked_sub(amount)
            .ok_or(LendingError::Overflow)?;

        if position.borrowed_amount > 0 {
            // Check if remaining collateral supports the debt
            let remaining_value_usdc = remaining_collateral
                .checked_mul(COLLATERAL_PRICE)
                .ok_or(LendingError::Overflow)?
                / USDC_DECIMALS;

            let max_debt = remaining_value_usdc
                .checked_mul(LTV_RATIO)
                .ok_or(LendingError::Overflow)?
                / 100;

            require!(position.borrowed_amount <= max_debt, LendingError::WithdrawalExceedsLTV);
        }

        // Transfer collateral from vault to user
        let collateral_mint_key = ctx.accounts.pool.collateral_mint;
        let seeds = &[
            b"pool",
            collateral_mint_key.as_ref(),
            &[ctx.accounts.pool.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.collateral_vault.to_account_info(),
            to: ctx.accounts.user_collateral_account.to_account_info(),
            authority: ctx.accounts.pool.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        );
        token::transfer(cpi_ctx, amount)?;

        // Update position
        let position = &mut ctx.accounts.position;
        position.collateral_amount = remaining_collateral;

        // Update pool state
        let pool = &mut ctx.accounts.pool;
        pool.total_collateral = pool.total_collateral.saturating_sub(amount);

        emit!(CollateralWithdrawn {
            user: ctx.accounts.user.key(),
            amount,
            remaining_collateral: position.collateral_amount,
        });

        Ok(())
    }

    /// Admin: Add USDC liquidity to the pool
    pub fn add_liquidity(ctx: Context<AddLiquidity>, amount: u64) -> Result<()> {
        require!(amount > 0, LendingError::ZeroAmount);

        let cpi_accounts = Transfer {
            from: ctx.accounts.admin_usdc_account.to_account_info(),
            to: ctx.accounts.usdc_vault.to_account_info(),
            authority: ctx.accounts.admin.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
        );
        token::transfer(cpi_ctx, amount)?;

        emit!(LiquidityAdded {
            admin: ctx.accounts.admin.key(),
            amount,
        });

        Ok(())
    }
}

// ============================================================================
// Account Structures
// ============================================================================

#[account]
pub struct LendingPool {
    pub admin: Pubkey,
    pub collateral_mint: Pubkey,  // DECIPHER token
    pub usdc_mint: Pubkey,
    pub collateral_vault: Pubkey,
    pub usdc_vault: Pubkey,
    pub total_collateral: u64,
    pub total_borrowed: u64,
    pub bump: u8,
}

impl LendingPool {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 32 + 32 + 8 + 8 + 1;
}

#[account]
pub struct UserPosition {
    pub owner: Pubkey,
    pub collateral_amount: u64,
    pub borrowed_amount: u64,
}

impl UserPosition {
    pub const LEN: usize = 8 + 32 + 8 + 8;
}

// ============================================================================
// Context Structures
// ============================================================================

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = LendingPool::LEN,
        seeds = [b"pool", collateral_mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, LendingPool>,

    pub collateral_mint: Account<'info, Mint>,
    pub usdc_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        token::mint = collateral_mint,
        token::authority = pool,
    )]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = admin,
        token::mint = usdc_mint,
        token::authority = pool,
    )]
    pub usdc_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct DepositCollateral<'info> {
    #[account(
        mut,
        seeds = [b"pool", pool.collateral_mint.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        init_if_needed,
        payer = user,
        space = UserPosition::LEN,
        seeds = [b"position", pool.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub position: Account<'info, UserPosition>,

    #[account(
        mut,
        constraint = collateral_vault.key() == pool.collateral_vault @ LendingError::InvalidVault
    )]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_collateral_account.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub user_collateral_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(
        mut,
        seeds = [b"pool", pool.collateral_mint.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), user.key().as_ref()],
        bump,
        constraint = position.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub position: Account<'info, UserPosition>,

    #[account(
        mut,
        constraint = usdc_vault.key() == pool.usdc_vault @ LendingError::InvalidVault
    )]
    pub usdc_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_usdc_account.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub user_usdc_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Repay<'info> {
    #[account(
        mut,
        seeds = [b"pool", pool.collateral_mint.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), user.key().as_ref()],
        bump,
        constraint = position.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub position: Account<'info, UserPosition>,

    #[account(
        mut,
        constraint = usdc_vault.key() == pool.usdc_vault @ LendingError::InvalidVault
    )]
    pub usdc_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_usdc_account.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub user_usdc_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct WithdrawCollateral<'info> {
    #[account(
        mut,
        seeds = [b"pool", pool.collateral_mint.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), user.key().as_ref()],
        bump,
        constraint = position.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub position: Account<'info, UserPosition>,

    #[account(
        mut,
        constraint = collateral_vault.key() == pool.collateral_vault @ LendingError::InvalidVault
    )]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_collateral_account.owner == user.key() @ LendingError::InvalidOwner
    )]
    pub user_collateral_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(
        mut,
        has_one = admin @ LendingError::Unauthorized
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        mut,
        constraint = usdc_vault.key() == pool.usdc_vault @ LendingError::InvalidVault
    )]
    pub usdc_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = admin_usdc_account.owner == admin.key() @ LendingError::InvalidOwner
    )]
    pub admin_usdc_account: Account<'info, TokenAccount>,

    pub admin: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

// ============================================================================
// Events
// ============================================================================

#[event]
pub struct PoolInitialized {
    pub admin: Pubkey,
    pub collateral_mint: Pubkey,
    pub usdc_mint: Pubkey,
}

#[event]
pub struct CollateralDeposited {
    pub user: Pubkey,
    pub amount: u64,
    pub total_collateral: u64,
}

#[event]
pub struct Borrowed {
    pub user: Pubkey,
    pub amount: u64,
    pub total_borrowed: u64,
}

#[event]
pub struct Repaid {
    pub user: Pubkey,
    pub amount: u64,
    pub remaining_debt: u64,
}

#[event]
pub struct CollateralWithdrawn {
    pub user: Pubkey,
    pub amount: u64,
    pub remaining_collateral: u64,
}

#[event]
pub struct LiquidityAdded {
    pub admin: Pubkey,
    pub amount: u64,
}

// ============================================================================
// Errors
// ============================================================================

#[error_code]
pub enum LendingError {
    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Amount must be greater than zero")]
    ZeroAmount,

    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Borrow amount exceeds LTV ratio")]
    ExceedsLTV,

    #[msg("Insufficient collateral")]
    InsufficientCollateral,

    #[msg("Withdrawal would exceed LTV ratio")]
    WithdrawalExceedsLTV,

    #[msg("Nothing to repay")]
    NothingToRepay,

    #[msg("Invalid vault")]
    InvalidVault,

    #[msg("Invalid owner")]
    InvalidOwner,
}
