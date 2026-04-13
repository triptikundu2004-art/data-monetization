#![no_std]

use soroban_sdk::{
    contract, contractimpl, symbol_short, Env, Symbol, Address, Map,
};

#[contract]
pub struct DataMarketplace;

#[contractimpl]
impl DataMarketplace {

    // Set data price (only owner can set)
    pub fn set_data_price(env: Env, owner: Address, data_id: Symbol, price: i128) {
        owner.require_auth();

        if price <= 0 {
            panic!("Price must be greater than zero");
        }

        // Load or initialize price map
        let mut prices: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&symbol_short!("PRICES"))
            .unwrap_or(Map::new(&env));

        // Load or initialize owner map
        let mut owners: Map<Symbol, Address> = env
            .storage()
            .instance()
            .get(&symbol_short!("OWNERS"))
            .unwrap_or(Map::new(&env));

        // Check ownership
        if let Some(existing_owner) = owners.get(data_id.clone()) {
            if existing_owner != owner {
                panic!("Only owner can update price");
            }
        } else {
            // First time → set owner
            owners.set(data_id.clone(), owner.clone());
        }

        prices.set(data_id.clone(), price);

        env.storage().instance().set(&symbol_short!("PRICES"), &prices);
        env.storage().instance().set(&symbol_short!("OWNERS"), &owners);
    }

    // Get data price safely
    pub fn get_data_price(env: Env, data_id: Symbol) -> i128 {
        let prices: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&symbol_short!("PRICES"))
            .unwrap_or(Map::new(&env));

        prices.get(data_id).unwrap_or(0)
    }

    // Purchase data access
    pub fn buy_data(env: Env, buyer: Address, data_id: Symbol) {
        buyer.require_auth();

        // Load price map
        let prices: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&symbol_short!("PRICES"))
            .unwrap_or(Map::new(&env));

        let price = match prices.get(data_id.clone()) {
            Some(p) => p,
            None => panic!("Data not found"),
        };

        if price <= 0 {
            panic!("Invalid price");
        }

        // Load access map
        let mut access: Map<(Address, Symbol), bool> = env
            .storage()
            .instance()
            .get(&symbol_short!("ACCESS"))
            .unwrap_or(Map::new(&env));

        // Prevent duplicate purchase
        if access.get((buyer.clone(), data_id.clone())).unwrap_or(false) {
            panic!("Already purchased");
        }

        // Grant access
        access.set((buyer.clone(), data_id.clone()), true);

        env.storage().instance().set(&symbol_short!("ACCESS"), &access);

        // 🚨 NOTE:
        // Token transfer logic should be added here using Soroban token contract
    }

    // Check access
    pub fn has_access(env: Env, user: Address, data_id: Symbol) -> bool {
        let access: Map<(Address, Symbol), bool> = env
            .storage()
            .instance()
            .get(&symbol_short!("ACCESS"))
            .unwrap_or(Map::new(&env));

        access.get((user, data_id)).unwrap_or(false)
    }
}