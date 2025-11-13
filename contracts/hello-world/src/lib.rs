#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, symbol_short, Symbol};

// NFT Membership structure with member details
#[contracttype]
#[derive(Clone)]
pub struct Membership {
    pub token_id: u64,
    pub owner: Address,
    pub club_name: String,
    pub tier: String,          // VIP, Premium, Standard
    pub issue_time: u64,
    pub expiry_time: u64,
    pub is_active: bool,
}

// Membership statistics
#[contracttype]
#[derive(Clone)]
pub struct MembershipStats {
    pub total_issued: u64,
    pub active_members: u64,
    pub expired_members: u64,
}

// Storage keys
const MEMBER_COUNT: Symbol = symbol_short!("M_COUNT");
const STATS: Symbol = symbol_short!("STATS");

// Mapping token_id to Membership
#[contracttype]
pub enum MembershipBook {
    Member(u64)
}

#[contract]
pub struct NFTMembershipContract;

#[contractimpl]
impl NFTMembershipContract {

    // Issue a new membership NFT to a member
    pub fn issue_membership(
        env: Env, 
        owner: Address, 
        club_name: String, 
        tier: String,
        validity_days: u64
    ) -> u64 {
        // Authenticate the caller
        owner.require_auth();
        
        // Get and increment membership counter
        let mut member_count: u64 = env.storage().instance().get(&MEMBER_COUNT).unwrap_or(0);
        member_count += 1;
        
        // Get current timestamp
        let issue_time = env.ledger().timestamp();
        let expiry_time = issue_time + (validity_days * 86400); // Convert days to seconds
        
        // Create new membership NFT
        let membership = Membership {
            token_id: member_count,
            owner: owner.clone(),
            club_name,
            tier,
            issue_time,
            expiry_time,
            is_active: true,
        };
        
        // Update statistics
        let mut stats = Self::get_stats(env.clone());
        stats.total_issued += 1;
        stats.active_members += 1;
        
        // Store membership and stats
        env.storage().instance().set(&MembershipBook::Member(member_count), &membership);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&MEMBER_COUNT, &member_count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Membership NFT issued - Token ID: {}", member_count);
        
        member_count
    }

    // Revoke or expire a membership
    pub fn revoke_membership(env: Env, token_id: u64, owner: Address) {
        // Authenticate the owner
        owner.require_auth();
        
        // Get membership details
        let mut membership = Self::view_membership(env.clone(), token_id);
        
        // Verify ownership and active status
        if membership.owner == owner && membership.is_active {
            membership.is_active = false;
            
            // Update statistics
            let mut stats = Self::get_stats(env.clone());
            stats.active_members -= 1;
            stats.expired_members += 1;
            
            // Store updated data
            env.storage().instance().set(&MembershipBook::Member(token_id), &membership);
            env.storage().instance().set(&STATS, &stats);
            
            env.storage().instance().extend_ttl(5000, 5000);
            
            log!(&env, "Membership NFT revoked - Token ID: {}", token_id);
        } else {
            log!(&env, "Cannot revoke - Invalid ownership or already inactive");
            panic!("Cannot revoke membership");
        }
    }

    // View membership details by token ID
    pub fn view_membership(env: Env, token_id: u64) -> Membership {
        let key = MembershipBook::Member(token_id);
        
        env.storage().instance().get(&key).unwrap_or(Membership {
            token_id: 0,
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            club_name: String::from_str(&env, "Not_Found"),
            tier: String::from_str(&env, "Not_Found"),
            issue_time: 0,
            expiry_time: 0,
            is_active: false,
        })
    }

    // Get overall membership statistics
    pub fn get_stats(env: Env) -> MembershipStats {
        env.storage().instance().get(&STATS).unwrap_or(MembershipStats {
            total_issued: 0,
            active_members: 0,
            expired_members: 0,
        })
    }
}