#![allow(deprecated)]

use crate::types::*;
use soroban_sdk::{Address, Env, Symbol};

pub fn asset_listed(e: &Env, asset: &AssetRecord) {
    let topics = (Symbol::new(e, "asset_listed"), asset.asset_id);
    e.events().publish(topics, asset.author.clone());
}

pub fn asset_sold(e: &Env, asset_id: u64, buyer: &Address, sale_id: u64, price: i128) {
    let topics = (Symbol::new(e, "asset_sold"), asset_id);
    e.events().publish(topics, (buyer.clone(), sale_id, price));
}

pub fn asset_delisted(e: &Env, asset_id: u64) {
    let topics = (Symbol::new(e, "asset_delisted"), asset_id);
    e.events().publish(topics, ());
}

pub fn derivative_listed(e: &Env, asset_id: u64, parent_asset_id: u64, author: &Address) {
    let topics = (Symbol::new(e, "derivative_listed"), asset_id);
    e.events()
        .publish(topics, (parent_asset_id, author.clone()));
}

pub fn royalty_paid(e: &Env, asset_id: u64, sale_id: u64, recipient: &Address, amount: i128) {
    let topics = (Symbol::new(e, "royalty_paid"), asset_id);
    e.events()
        .publish(topics, (sale_id, recipient.clone(), amount));
}

pub fn offer_created(e: &Env, offer_id: u64, asset_id: u64, offerer: &Address) {
    let topics = (Symbol::new(e, "offer_created"), offer_id);
    e.events().publish(topics, (asset_id, offerer.clone()));
}

pub fn offer_accepted(e: &Env, offer_id: u64, asset_id: u64) {
    let topics = (Symbol::new(e, "offer_accepted"), offer_id);
    e.events().publish(topics, asset_id);
}

pub fn offer_rejected(e: &Env, offer_id: u64, asset_id: u64) {
    let topics = (Symbol::new(e, "offer_rejected"), offer_id);
    e.events().publish(topics, asset_id);
}

pub fn offer_withdrawn(e: &Env, offer_id: u64, asset_id: u64) {
    let topics = (Symbol::new(e, "offer_withdrawn"), offer_id);
    e.events().publish(topics, asset_id);
}

pub fn admin_changed(e: &Env, old_admin: &Address, new_admin: &Address) {
    let topics = (Symbol::new(e, "admin_changed"),);
    e.events()
        .publish(topics, (old_admin.clone(), new_admin.clone()));
}

pub fn fee_updated(e: &Env, old_bps: u32, new_bps: u32) {
    let topics = (Symbol::new(e, "fee_updated"),);
    e.events().publish(topics, (old_bps, new_bps));
}

pub fn contract_paused(e: &Env) {
    let topics = (Symbol::new(e, "contract_paused"),);
    e.events().publish(topics, ());
}

pub fn contract_unpaused(e: &Env) {
    let topics = (Symbol::new(e, "contract_unpaused"),);
    e.events().publish(topics, ());
}
