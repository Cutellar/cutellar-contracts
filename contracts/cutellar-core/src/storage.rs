use crate::types::*;
use soroban_sdk::{panic_with_error, Address, Env, Vec};

pub fn get_admin(e: &Env) -> Address {
    match e
        .storage()
        .persistent()
        .get::<DataKey, Address>(&DataKey::Admin)
    {
        Some(a) => a,
        None => panic_with_error!(e, Error::NotInitialized),
    }
}

pub fn is_initialized(e: &Env) -> bool {
    e.storage()
        .persistent()
        .get::<DataKey, bool>(&DataKey::Initialized)
        .unwrap_or(false)
}

pub fn set_initialized(e: &Env) {
    e.storage().persistent().set(&DataKey::Initialized, &true);
}

pub fn set_admin(e: &Env, admin: &Address) {
    e.storage().persistent().set(&DataKey::Admin, admin);
}

pub fn set_pending_admin(e: &Env, admin: &Address) {
    e.storage().persistent().set(&DataKey::PendingAdmin, admin);
}

pub fn get_pending_admin(e: &Env) -> Option<Address> {
    e.storage()
        .persistent()
        .get::<DataKey, Address>(&DataKey::PendingAdmin)
}

pub fn clear_pending_admin(e: &Env) {
    e.storage().persistent().remove(&DataKey::PendingAdmin);
}

pub fn get_protocol_fee_bps(e: &Env) -> u32 {
    e.storage()
        .persistent()
        .get::<DataKey, u32>(&DataKey::ProtocolFeeBps)
        .unwrap_or(1500) // 15% default
}

pub fn set_protocol_fee_bps(e: &Env, bps: u32) {
    e.storage().persistent().set(&DataKey::ProtocolFeeBps, &bps);
}

pub fn is_paused(e: &Env) -> bool {
    e.storage()
        .persistent()
        .get::<DataKey, bool>(&DataKey::IsPaused)
        .unwrap_or(false)
}

pub fn set_paused(e: &Env, paused: bool) {
    e.storage().persistent().set(&DataKey::IsPaused, &paused);
}

pub fn get_asset_count(e: &Env) -> u64 {
    e.storage()
        .persistent()
        .get::<DataKey, u64>(&DataKey::AssetCount)
        .unwrap_or(0)
}

pub fn increment_asset_count(e: &Env) -> u64 {
    let current = get_asset_count(e);
    let next = current + 1;
    e.storage().persistent().set(&DataKey::AssetCount, &next);
    next
}

pub fn get_asset(e: &Env, asset_id: &u64) -> Option<AssetRecord> {
    e.storage()
        .persistent()
        .get::<DataKey, AssetRecord>(&DataKey::Asset(*asset_id))
}

pub fn set_asset(e: &Env, asset: &AssetRecord) {
    e.storage()
        .persistent()
        .set(&DataKey::Asset(asset.asset_id), asset);
}

pub fn get_sale_count(e: &Env) -> u64 {
    e.storage()
        .persistent()
        .get::<DataKey, u64>(&DataKey::SaleCount)
        .unwrap_or(0)
}

pub fn increment_sale_count(e: &Env) -> u64 {
    let current = get_sale_count(e);
    let next = current + 1;
    e.storage().persistent().set(&DataKey::SaleCount, &next);
    next
}

pub fn get_sale(e: &Env, sale_id: &u64) -> Option<SaleRecord> {
    e.storage()
        .persistent()
        .get::<DataKey, SaleRecord>(&DataKey::Sale(*sale_id))
}

pub fn set_sale(e: &Env, sale: &SaleRecord) {
    e.storage()
        .persistent()
        .set(&DataKey::Sale(sale.sale_id), sale);
}

pub fn add_sale_to_asset(e: &Env, asset_id: &u64, sale_id: &u64) {
    let key = DataKey::AssetSales(*asset_id);
    let mut sales: Vec<u64> = e
        .storage()
        .persistent()
        .get::<DataKey, Vec<u64>>(&key)
        .unwrap_or_else(|| soroban_sdk::vec![e]);
    sales.push_back(*sale_id);
    e.storage().persistent().set(&key, &sales);
}

pub fn set_license_verification(e: &Env, asset_id: &u64, buyer: &Address) {
    e.storage().persistent().set(
        &DataKey::LicenseVerification(*asset_id, buyer.clone()),
        &true,
    );
}

pub fn has_license(e: &Env, asset_id: &u64, buyer: &Address) -> bool {
    e.storage()
        .persistent()
        .get::<DataKey, bool>(&DataKey::LicenseVerification(*asset_id, buyer.clone()))
        .unwrap_or(false)
}

pub fn set_derivative_chain(e: &Env, asset_id: &u64, parent_id: &u64) {
    e.storage()
        .persistent()
        .set(&DataKey::DerivativeChain(*asset_id), parent_id);
}

pub fn get_derivative_parent(e: &Env, asset_id: &u64) -> Option<u64> {
    e.storage()
        .persistent()
        .get::<DataKey, u64>(&DataKey::DerivativeChain(*asset_id))
}

pub fn get_full_chain(e: &Env, asset_id: &u64) -> Vec<u64> {
    let mut chain = soroban_sdk::vec![e];
    chain.push_back(*asset_id);
    let mut current = *asset_id;
    while let Some(parent_id) = get_derivative_parent(e, &current) {
        chain.push_front(parent_id);
        current = parent_id;
    }
    chain
}

pub fn get_offer_count(e: &Env) -> u64 {
    e.storage()
        .persistent()
        .get::<DataKey, u64>(&DataKey::OfferCount)
        .unwrap_or(0)
}

pub fn increment_offer_count(e: &Env) -> u64 {
    let current = get_offer_count(e);
    let next = current + 1;
    e.storage().persistent().set(&DataKey::OfferCount, &next);
    next
}

pub fn get_offer(e: &Env, offer_id: &u64) -> Option<Offer> {
    e.storage()
        .persistent()
        .get::<DataKey, Offer>(&DataKey::Offer(*offer_id))
}

pub fn set_offer(e: &Env, offer: &Offer) {
    e.storage()
        .persistent()
        .set(&DataKey::Offer(offer.offer_id), offer);
}

pub fn add_offer_to_asset(e: &Env, asset_id: &u64, offer_id: &u64) {
    let key = DataKey::AssetOffers(*asset_id);
    let mut offers: Vec<u64> = e
        .storage()
        .persistent()
        .get::<DataKey, Vec<u64>>(&key)
        .unwrap_or_else(|| soroban_sdk::vec![e]);
    offers.push_back(*offer_id);
    e.storage().persistent().set(&key, &offers);
}

pub fn add_offer_to_offerer(e: &Env, offerer: &Address, offer_id: &u64) {
    let key = DataKey::OffererOffers(offerer.clone());
    let mut offers: Vec<u64> = e
        .storage()
        .persistent()
        .get::<DataKey, Vec<u64>>(&key)
        .unwrap_or_else(|| soroban_sdk::vec![e]);
    offers.push_back(*offer_id);
    e.storage().persistent().set(&key, &offers);
}
