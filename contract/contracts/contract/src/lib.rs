#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol, Address, Map};

#[contract]
pub struct TicketNFT;

#[contractimpl]
impl TicketNFT {

    // Mint a new ticket NFT
    pub fn mint_ticket(env: Env, owner: Address, ticket_id: u64, event_name: Symbol) {
        let key = (symbol_short!("TICKET"), ticket_id);

        // Check if already exists
        if env.storage().instance().has(&key) {
            panic!("Ticket already exists");
        }

        // Store ticket owner
        env.storage().instance().set(&key, &owner);

        // Store event info
        let event_key = (symbol_short!("EVENT"), ticket_id);
        env.storage().instance().set(&event_key, &event_name);
    }

    // Get ticket owner
    pub fn get_owner(env: Env, ticket_id: u64) -> Address {
        let key = (symbol_short!("TICKET"), ticket_id);

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or_else(|| panic!("Ticket not found"))
    }

    // Transfer ticket
    pub fn transfer(env: Env, from: Address, to: Address, ticket_id: u64) {
        from.require_auth();

        let key = (symbol_short!("TICKET"), ticket_id);

        let owner: Address = env.storage()
            .instance()
            .get(&key)
            .unwrap();

        if owner != from {
            panic!("Not the owner");
        }

        env.storage().instance().set(&key, &to);
    }

    // Get event details
    pub fn get_event(env: Env, ticket_id: u64) -> Symbol {
        let event_key = (symbol_short!("EVENT"), ticket_id);

        env.storage()
            .instance()
            .get(&event_key)
            .unwrap_or_else(|| panic!("Event not found"))
    }
}