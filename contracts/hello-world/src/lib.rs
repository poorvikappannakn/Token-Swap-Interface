#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, String, Address, token};

// Structure to store swap pool information
#[contracttype]
#[derive(Clone)]
pub struct SwapPool {
    pub token_a: Address,        // Address of first token
    pub token_b: Address,        // Address of second token
    pub reserve_a: i128,         // Reserve amount of token A
    pub reserve_b: i128,         // Reserve amount of token B
    pub total_swaps: u64,        // Total number of swaps executed
}

#[contract]
pub struct TokenSwapContract;

#[contractimpl]
impl TokenSwapContract {
    
    // Initialize the swap pool with two tokens
    pub fn initialize(
        env: Env, 
        token_a: Address, 
        token_b: Address, 
        initial_a: i128, 
        initial_b: i128
    ) {
        // Create new swap pool
        let pool = SwapPool {
            token_a: token_a.clone(),
            token_b: token_b.clone(),
            reserve_a: initial_a,
            reserve_b: initial_b,
            total_swaps: 0,
        };
        
        // Store the pool in contract storage
        env.storage().instance().set(&token_a, &pool);
        
        log!(&env, "Swap pool initialized with reserves: {} and {}", initial_a, initial_b);
    }
    
    // Swap token A for token B
    pub fn swap_a_to_b(
        env: Env,
        user: Address,
        token_a: Address,
        amount_in: i128
    ) -> i128 {
        // Authenticate user
        user.require_auth();
        
        // Get pool data
        let mut pool: SwapPool = env.storage().instance()
            .get(&token_a)
            .unwrap_or(SwapPool {
                token_a: token_a.clone(),
                token_b: Address::from_string(&String::from_str(&env, "default")),
                reserve_a: 0,
                reserve_b: 0,
                total_swaps: 0,
            });
        
        // Calculate output amount using constant product formula (x * y = k)
        // amount_out = (amount_in * reserve_b) / (reserve_a + amount_in)
        let amount_out = (amount_in * pool.reserve_b) / (pool.reserve_a + amount_in);
        
        // Update reserves
        pool.reserve_a += amount_in;
        pool.reserve_b -= amount_out;
        pool.total_swaps += 1;
        
        // Transfer tokens
        let token_a_client = token::Client::new(&env, &pool.token_a);
        let token_b_client = token::Client::new(&env, &pool.token_b);
        
        token_a_client.transfer(&user, &env.current_contract_address(), &amount_in);
        token_b_client.transfer(&env.current_contract_address(), &user, &amount_out);
        
        // Save updated pool
        env.storage().instance().set(&token_a, &pool);
        
        log!(&env, "Swapped {} of Token A for {} of Token B", amount_in, amount_out);
        
        amount_out
    }
    
    // Get current swap rate (how much token B you get for 1 token A)
    pub fn get_swap_rate(env: Env, token_a: Address) -> i128 {
        let pool: SwapPool = env.storage().instance()
            .get(&token_a)
            .unwrap_or(SwapPool {
                token_a: token_a.clone(),
                token_b: Address::from_string(&String::from_str(&env, "default")),
                reserve_a: 1,
                reserve_b: 1,
                total_swaps: 0,
            });
        
        // Calculate rate: reserve_b / reserve_a
        if pool.reserve_a == 0 {
            return 0;
        }
        
        pool.reserve_b / pool.reserve_a
    }
    
    // View pool information
    pub fn view_pool(env: Env, token_a: Address) -> SwapPool {
        env.storage().instance()
            .get(&token_a)
            .unwrap_or(SwapPool {
                token_a: token_a.clone(),
                token_b: Address::from_string(&String::from_str(&env, "default")),
                reserve_a: 0,
                reserve_b: 0,
                total_swaps: 0,
            })
    }
}