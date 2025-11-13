#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Structure to store swap details
#[contracttype]
#[derive(Clone)]
pub struct SwapOffer {
    pub swap_id: u64,
    pub initiator: Address,
    pub initiator_asset: Symbol,
    pub initiator_amount: i128,
    pub receiver_asset: Symbol,
    pub receiver_amount: i128,
    pub receiver: Address,
    pub is_completed: bool,
    pub is_cancelled: bool,
    pub created_time: u64,
}

// Mapping swap_id to SwapOffer
#[contracttype]
pub enum SwapBook {
    Swap(u64)
}

// Counter for generating unique swap IDs
const SWAP_COUNT: Symbol = symbol_short!("SWAP_CNT");

#[contract]
pub struct AtomicSwapContract;

#[contractimpl]
impl AtomicSwapContract {
    
    /// Creates a new atomic swap offer
    /// initiator: Address of the person creating the swap
    /// receiver: Address of the person who will accept the swap
    /// initiator_asset: Asset symbol the initiator is offering
    /// initiator_amount: Amount of asset the initiator is offering
    /// receiver_asset: Asset symbol the receiver should provide
    /// receiver_amount: Amount of asset the receiver should provide
    pub fn create_swap(
        env: Env,
        initiator: Address,
        receiver: Address,
        initiator_asset: Symbol,
        initiator_amount: i128,
        receiver_asset: Symbol,
        receiver_amount: i128,
    ) -> u64 {
        // Verify the initiator
        initiator.require_auth();
        
        // Get and increment swap counter
        let mut swap_count: u64 = env.storage().instance().get(&SWAP_COUNT).unwrap_or(0);
        swap_count += 1;
        
        // Get current timestamp
        let time = env.ledger().timestamp();
        
        // Create new swap offer
        let swap_offer = SwapOffer {
            swap_id: swap_count,
            initiator: initiator.clone(),
            initiator_asset,
            initiator_amount,
            receiver_asset,
            receiver_amount,
            receiver: receiver.clone(),
            is_completed: false,
            is_cancelled: false,
            created_time: time,
        };
        
        // Store the swap offer
        env.storage().instance().set(&SwapBook::Swap(swap_count), &swap_offer);
        env.storage().instance().set(&SWAP_COUNT, &swap_count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Swap Created with ID: {}", swap_count);
        swap_count
    }
    
    /// Executes the atomic swap
    /// swap_id: ID of the swap to execute
    /// receiver: Address of the person accepting the swap (must match the offer)
    pub fn execute_swap(env: Env, swap_id: u64, receiver: Address) {
        // Verify the receiver
        receiver.require_auth();
        
        // Get the swap offer
        let mut swap_offer = Self::view_swap(env.clone(), swap_id);
        
        // Validate swap can be executed
        if swap_offer.swap_id == 0 {
            log!(&env, "Swap not found!");
            panic!("Swap not found!");
        }
        
        if swap_offer.is_completed {
            log!(&env, "Swap already completed!");
            panic!("Swap already completed!");
        }
        
        if swap_offer.is_cancelled {
            log!(&env, "Swap is cancelled!");
            panic!("Swap is cancelled!");
        }
        
        if swap_offer.receiver != receiver {
            log!(&env, "Unauthorized receiver!");
            panic!("Unauthorized receiver!");
        }
        
        // Mark swap as completed
        swap_offer.is_completed = true;
        
        // Store updated swap
        env.storage().instance().set(&SwapBook::Swap(swap_id), &swap_offer);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Swap ID: {} executed successfully!", swap_id);
    }
    
    /// Cancels a swap offer
    /// swap_id: ID of the swap to cancel
    /// initiator: Address of the person who created the swap
    pub fn cancel_swap(env: Env, swap_id: u64, initiator: Address) {
        // Verify the initiator
        initiator.require_auth();
        
        // Get the swap offer
        let mut swap_offer = Self::view_swap(env.clone(), swap_id);
        
        // Validate swap can be cancelled
        if swap_offer.swap_id == 0 {
            log!(&env, "Swap not found!");
            panic!("Swap not found!");
        }
        
        if swap_offer.is_completed {
            log!(&env, "Cannot cancel completed swap!");
            panic!("Cannot cancel completed swap!");
        }
        
        if swap_offer.is_cancelled {
            log!(&env, "Swap already cancelled!");
            panic!("Swap already cancelled!");
        }
        
        if swap_offer.initiator != initiator {
            log!(&env, "Unauthorized cancellation!");
            panic!("Unauthorized cancellation!");
        }
        
        // Mark swap as cancelled
        swap_offer.is_cancelled = true;
        
        // Store updated swap
        env.storage().instance().set(&SwapBook::Swap(swap_id), &swap_offer);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Swap ID: {} cancelled!", swap_id);
    }
    
    /// View swap details by swap_id
    pub fn view_swap(env: Env, swap_id: u64) -> SwapOffer {
        let key = SwapBook::Swap(swap_id);
        
        env.storage().instance().get(&key).unwrap_or(SwapOffer {
            swap_id: 0,
            initiator: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            initiator_asset: symbol_short!("NOTFOUND"),
            initiator_amount: 0,
            receiver_asset: symbol_short!("NOTFOUND"),
            receiver_amount: 0,
            receiver: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            is_completed: false,
            is_cancelled: false,
            created_time: 0,
        })
    }
}