use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, MintTo, Burn, Transfer};

declare_id!("DcphrTkn1111111111111111111111111111111111");

#[program]
pub mod decipher_token {
    use super::*;

    /// Initialize the DECIPHER token bridge receiver
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let bridge = &mut ctx.accounts.bridge;
        bridge.admin = ctx.accounts.admin.key();
        bridge.mint = ctx.accounts.mint.key();
        bridge.ccip_router = Pubkey::default(); // Set later
        bridge.is_paused = false;
        bridge.bump = ctx.bumps.bridge;

        emit!(BridgeInitialized {
            admin: bridge.admin,
            mint: bridge.mint,
        });

        Ok(())
    }

    /// Set CCIP Router address (admin only)
    pub fn set_ccip_router(ctx: Context<AdminOnly>, router: Pubkey) -> Result<()> {
        let bridge = &mut ctx.accounts.bridge;
        bridge.ccip_router = router;
        Ok(())
    }

    /// Mint tokens when received from Ethereum via CCIP
    /// Called by CCIP router when tokens arrive from Ethereum
    pub fn bridge_mint(
        ctx: Context<BridgeMint>,
        amount: u64,
        _eth_sender: [u8; 20], // Ethereum sender address
    ) -> Result<()> {
        let bridge = &ctx.accounts.bridge;

        require!(!bridge.is_paused, BridgeError::Paused);
        require!(amount > 0, BridgeError::ZeroAmount);

        // Mint tokens to receiver
        let mint_key = ctx.accounts.mint.key();
        let seeds = &[
            b"bridge",
            mint_key.as_ref(),
            &[bridge.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        let cpi_accounts = MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.receiver_token_account.to_account_info(),
            authority: ctx.accounts.bridge.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        );
        token::mint_to(cpi_ctx, amount)?;

        emit!(TokensMinted {
            receiver: ctx.accounts.receiver.key(),
            amount,
        });

        Ok(())
    }

    /// Burn tokens to send to Ethereum via CCIP
    pub fn bridge_burn(
        ctx: Context<BridgeBurn>,
        amount: u64,
        eth_receiver: [u8; 20], // Ethereum receiver address
    ) -> Result<()> {
        let bridge = &ctx.accounts.bridge;

        require!(!bridge.is_paused, BridgeError::Paused);
        require!(amount > 0, BridgeError::ZeroAmount);

        // Burn tokens from sender
        let cpi_accounts = Burn {
            mint: ctx.accounts.mint.to_account_info(),
            from: ctx.accounts.sender_token_account.to_account_info(),
            authority: ctx.accounts.sender.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
        );
        token::burn(cpi_ctx, amount)?;

        emit!(TokensBurned {
            sender: ctx.accounts.sender.key(),
            amount,
            eth_receiver,
        });

        Ok(())
    }

    /// Pause bridge (admin only)
    pub fn pause(ctx: Context<AdminOnly>) -> Result<()> {
        let bridge = &mut ctx.accounts.bridge;
        bridge.is_paused = true;
        Ok(())
    }

    /// Unpause bridge (admin only)
    pub fn unpause(ctx: Context<AdminOnly>) -> Result<()> {
        let bridge = &mut ctx.accounts.bridge;
        bridge.is_paused = false;
        Ok(())
    }
}

// ============================================================================
// Account Structures
// ============================================================================

#[account]
pub struct Bridge {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub ccip_router: Pubkey,
    pub is_paused: bool,
    pub bump: u8,
}

impl Bridge {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 1 + 1;
}

// ============================================================================
// Context Structures
// ============================================================================

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = Bridge::LEN,
        seeds = [b"bridge", mint.key().as_ref()],
        bump
    )]
    pub bridge: Account<'info, Bridge>,

    #[account(
        constraint = mint.mint_authority.unwrap() == bridge.key() @ BridgeError::InvalidMintAuthority
    )]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AdminOnly<'info> {
    #[account(
        mut,
        has_one = admin @ BridgeError::Unauthorized
    )]
    pub bridge: Account<'info, Bridge>,

    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct BridgeMint<'info> {
    #[account(
        seeds = [b"bridge", mint.key().as_ref()],
        bump = bridge.bump
    )]
    pub bridge: Account<'info, Bridge>,

    #[account(
        mut,
        constraint = mint.key() == bridge.mint @ BridgeError::InvalidMint
    )]
    pub mint: Account<'info, Mint>,

    /// CHECK: CCIP Router or authorized caller
    pub ccip_caller: Signer<'info>,

    /// CHECK: Token receiver
    pub receiver: AccountInfo<'info>,

    #[account(
        mut,
        constraint = receiver_token_account.owner == receiver.key() @ BridgeError::InvalidOwner
    )]
    pub receiver_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct BridgeBurn<'info> {
    #[account(
        seeds = [b"bridge", mint.key().as_ref()],
        bump = bridge.bump
    )]
    pub bridge: Account<'info, Bridge>,

    #[account(
        mut,
        constraint = mint.key() == bridge.mint @ BridgeError::InvalidMint
    )]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        mut,
        constraint = sender_token_account.owner == sender.key() @ BridgeError::InvalidOwner
    )]
    pub sender_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

// ============================================================================
// Events
// ============================================================================

#[event]
pub struct BridgeInitialized {
    pub admin: Pubkey,
    pub mint: Pubkey,
}

#[event]
pub struct TokensMinted {
    pub receiver: Pubkey,
    pub amount: u64,
}

#[event]
pub struct TokensBurned {
    pub sender: Pubkey,
    pub amount: u64,
    pub eth_receiver: [u8; 20],
}

// ============================================================================
// Errors
// ============================================================================

#[error_code]
pub enum BridgeError {
    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Bridge is paused")]
    Paused,

    #[msg("Amount must be greater than zero")]
    ZeroAmount,

    #[msg("Invalid mint")]
    InvalidMint,

    #[msg("Invalid mint authority")]
    InvalidMintAuthority,

    #[msg("Invalid owner")]
    InvalidOwner,
}
