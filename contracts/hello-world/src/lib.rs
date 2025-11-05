#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, symbol_short, Symbol};

// Domain registration structure
#[contracttype]
#[derive(Clone)]
pub struct DomainRecord {
    pub domain_name: String,
    pub owner: Address,
    pub ip_address: String,
    pub registered_at: u64,
    pub expires_at: u64,
}

// Mapping domain name to its record
#[contracttype]
pub enum DomainBook {
    Domain(String)
}

// Counter for total registered domains
const TOTAL_DOMAINS: Symbol = symbol_short!("T_DOMAINS");

#[contract]
pub struct DecentralizedDNS;

#[contractimpl]
impl DecentralizedDNS {
    
    // Register a new domain name
    pub fn register_domain(
        env: Env, 
        owner: Address, 
        domain_name: String, 
        ip_address: String,
        duration_seconds: u64
    ) -> bool {
        owner.require_auth();
        
        // Check if domain already exists
        let existing_domain = Self::resolve_domain(env.clone(), domain_name.clone());
        
        if existing_domain.owner != owner && existing_domain.expires_at > env.ledger().timestamp() {
            log!(&env, "Domain already registered and not expired");
            panic!("Domain already registered");
        }
        
        let current_time = env.ledger().timestamp();
        let expires_at = current_time + duration_seconds;
        
        let domain_record = DomainRecord {
            domain_name: domain_name.clone(),
            owner: owner.clone(),
            ip_address,
            registered_at: current_time,
            expires_at,
        };
        
        // Store domain record
        env.storage().instance().set(&DomainBook::Domain(domain_name.clone()), &domain_record);
        
        // Update total domains counter
        let mut total: u64 = env.storage().instance().get(&TOTAL_DOMAINS).unwrap_or(0);
        total += 1;
        env.storage().instance().set(&TOTAL_DOMAINS, &total);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Domain registered: {}", domain_name);
        true
    }
    
    // Resolve domain name to IP address
    pub fn resolve_domain(env: Env, domain_name: String) -> DomainRecord {
        let key = DomainBook::Domain(domain_name.clone());
        
        env.storage().instance().get(&key).unwrap_or(DomainRecord {
            domain_name: String::from_str(&env, "Not_Found"),
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            ip_address: String::from_str(&env, "0.0.0.0"),
            registered_at: 0,
            expires_at: 0,
        })
    }
    
    // Update IP address for owned domain
    pub fn update_ip(env: Env, owner: Address, domain_name: String, new_ip: String) -> bool {
        owner.require_auth();
        
        let mut domain_record = Self::resolve_domain(env.clone(), domain_name.clone());
        
        // Verify ownership and expiry
        if domain_record.owner != owner {
            log!(&env, "Not authorized to update this domain");
            panic!("Not authorized");
        }
        
        if domain_record.expires_at < env.ledger().timestamp() {
            log!(&env, "Domain has expired");
            panic!("Domain expired");
        }
        
        domain_record.ip_address = new_ip;
        
        env.storage().instance().set(&DomainBook::Domain(domain_name.clone()), &domain_record);
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "IP updated for domain: {}", domain_name);
        true
    }
    
    // Get total registered domains count
    pub fn get_total_domains(env: Env) -> u64 {
        env.storage().instance().get(&TOTAL_DOMAINS).unwrap_or(0)
    }
}