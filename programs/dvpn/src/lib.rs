use anchor_lang::prelude::*;

declare_id!("2CK6gCxcfaX5JuCfJRnn7ZBf6V5ZpiK69T9yeHRJP7Vq"); // <-- replace after deploy

pub const PROVIDER_SEED: &[u8] = b"provider";
pub const NODE_SEED: &[u8] = b"node";
pub const SESSION_SEED: &[u8] = b"session";

#[program]
pub mod dvpn {
    use super::*;

    pub fn register_provider(ctx: Context<RegisterProvider>) -> Result<()> {
        let provider = &mut ctx.accounts.provider;
        provider.authority = ctx.accounts.authority.key();
        provider.node_count = 0;
        provider.bump = ctx.bumps.provider;
        Ok(())
    }

    pub fn register_node(
        ctx: Context<RegisterNode>,
        node_id: u64,
        endpoint: String,
        region: String,
        price_per_minute_lamports: u64,
        wg_server_pubkey: [u8; 32],
    ) -> Result<()> {
        require!(endpoint.len() <= 80, DvpnError::StringTooLong);
        require!(region.len() <= 12, DvpnError::StringTooLong);

        let provider = &mut ctx.accounts.provider;
        require_keys_eq!(provider.authority, ctx.accounts.authority.key(), DvpnError::Unauthorized);

        let node = &mut ctx.accounts.node;
        node.provider = provider.key();
        node.node_id = node_id;
        node.endpoint = endpoint;
        node.region = region;
        node.price_per_minute_lamports = price_per_minute_lamports;
        node.wg_server_pubkey = wg_server_pubkey;
        node.bump = ctx.bumps.node;

        provider.node_count = provider.node_count.saturating_add(1);
        Ok(())
    }

    pub fn open_session(
        ctx: Context<OpenSession>,
        session_id: u64,
        minutes: u32,
    ) -> Result<()> {
        require!(minutes > 0, DvpnError::InvalidMinutes);

        let now = Clock::get()?.unix_timestamp;
        let node = &ctx.accounts.node;

        let cost = (minutes as u64)
            .checked_mul(node.price_per_minute_lamports)
            .ok_or(DvpnError::MathOverflow)?;

        // Transfer SOL from user -> session PDA (escrow)
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.user.key(),
            &ctx.accounts.session.key(),
            cost,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.user.to_account_info(),
                ctx.accounts.session.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        let session = &mut ctx.accounts.session;
        session.user = ctx.accounts.user.key();
        session.node = node.key();
        session.session_id = session_id;
        session.start_ts = now;
        session.end_ts = now + (minutes as i64) * 60;
        session.escrow_lamports = cost;
        session.state = SessionState::Active;
        session.bump = ctx.bumps.session;

        Ok(())
    }

    // Optional early close by user (MVP: no refund, just marks closed)
    pub fn close_session(ctx: Context<CloseSession>) -> Result<()> {
        let session = &mut ctx.accounts.session;
        require_keys_eq!(session.user, ctx.accounts.user.key(), DvpnError::Unauthorized);

        session.state = SessionState::Closed;
        Ok(())
    }

    // Provider claims escrow AFTER session ends OR if user closed it
    pub fn claim_payout(ctx: Context<ClaimPayout>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;

        let provider = &ctx.accounts.provider;
        require_keys_eq!(provider.authority, ctx.accounts.authority.key(), DvpnError::Unauthorized);

        let session = &mut ctx.accounts.session;
        let ended = now >= session.end_ts;
        let closed = session.state == SessionState::Closed;

        require!(ended || closed, DvpnError::SessionNotEnded);
        require!(session.state != SessionState::Claimed, DvpnError::AlreadyClaimed);

        // Move SOL from session PDA -> provider authority
        let amount = session.escrow_lamports;

        **session.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.authority.to_account_info().try_borrow_mut_lamports()? += amount;

        session.state = SessionState::Claimed;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct RegisterProvider<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Provider::MAX_SIZE,
        seeds = [PROVIDER_SEED, authority.key().as_ref()],
        bump
    )]
    pub provider: Account<'info, Provider>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(node_id: u64)]
pub struct RegisterNode<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [PROVIDER_SEED, authority.key().as_ref()],
        bump = provider.bump
    )]
    pub provider: Account<'info, Provider>,

    #[account(
        init,
        payer = authority,
        space = 8 + Node::MAX_SIZE,
        seeds = [
            NODE_SEED,
            provider.key().as_ref(),
            &node_id.to_le_bytes()
        ],
        bump
    )]
    pub node: Account<'info, Node>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(session_id: u64)]
pub struct OpenSession<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub provider: Account<'info, Provider>,

    pub node: Account<'info, Node>,

    #[account(
        init,
        payer = user,
        space = 8 + Session::MAX_SIZE,
        seeds = [
            SESSION_SEED,
            user.key().as_ref(),
            node.key().as_ref(),
            &session_id.to_le_bytes()
        ],
        bump
    )]
    pub session: Account<'info, Session>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseSession<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub session: Account<'info, Session>,
}

#[derive(Accounts)]
pub struct ClaimPayout<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        seeds = [PROVIDER_SEED, authority.key().as_ref()],
        bump = provider.bump
    )]
    pub provider: Account<'info, Provider>,

    #[account(mut)]
    pub session: Account<'info, Session>,
}

#[account]
pub struct Provider {
    pub authority: Pubkey,
    pub node_count: u64,
    pub bump: u8,
}
impl Provider {
    pub const MAX_SIZE: usize = 32 + 8 + 1;
}

#[account]
pub struct Node {
    pub provider: Pubkey,
    pub node_id: u64,
    pub endpoint: String,                 // <= 80
    pub region: String,                   // <= 12
    pub price_per_minute_lamports: u64,
    pub wg_server_pubkey: [u8; 32],
    pub bump: u8,
}
impl Node {
    // String storage: 4 bytes len + max bytes
    pub const MAX_SIZE: usize =
        32 + 8 +
        (4 + 80) +
        (4 + 12) +
        8 +
        32 +
        1;
}

#[account]
pub struct Session {
    pub user: Pubkey,
    pub node: Pubkey,
    pub session_id: u64,
    pub start_ts: i64,
    pub end_ts: i64,
    pub escrow_lamports: u64,
    pub state: SessionState,
    pub bump: u8,
}
impl Session {
    pub const MAX_SIZE: usize =
        32 + 32 + 8 + 8 + 8 + 8 + 1 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Active,
    Closed,
    Claimed,
}

#[error_code]
pub enum DvpnError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("String too long")]
    StringTooLong,
    #[msg("Invalid minutes")]
    InvalidMinutes,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Session not ended yet")]
    SessionNotEnded,
    #[msg("Already claimed")]
    AlreadyClaimed,
}