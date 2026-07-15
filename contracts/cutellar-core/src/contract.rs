use crate::events;
use crate::storage;
use crate::types::*;
use soroban_sdk::{contract, contractimpl, panic_with_error, Address, Env, Symbol, Vec};

fn require_not_paused(e: &Env) {
    if storage::is_paused(e) {
        panic_with_error!(e, Error::ContractPaused);
    }
}

fn require_admin(e: &Env) {
    let admin = storage::get_admin(e);
    admin.require_auth();
}

#[contract]
pub struct CutellarContract;

#[contractimpl]
impl CutellarContract {
    pub fn initialize(e: Env, admin: Address, protocol_fee_bps: u32) {
        if storage::is_initialized(&e) {
            panic_with_error!((&e), Error::AlreadyInitialized);
        }
        if protocol_fee_bps > 5000 {
            panic_with_error!((&e), Error::InvalidBps);
        }
        storage::set_initialized(&e);
        storage::set_admin(&e, &admin);
        storage::set_protocol_fee_bps(&e, protocol_fee_bps);
    }

    pub fn transfer_admin(e: Env, new_admin: Address) {
        require_admin(&e);
        let old_admin = storage::get_admin(&e);
        storage::set_pending_admin(&e, &new_admin);
        events::admin_changed(&e, &old_admin, &new_admin);
    }

    pub fn accept_admin(e: Env) {
        let pending = storage::get_pending_admin(&e);
        match pending {
            Some(p) => {
                p.require_auth();
                storage::set_admin(&e, &p);
                storage::clear_pending_admin(&e);
            }
            None => panic_with_error!((&e), Error::NotAdmin),
        }
    }

    pub fn set_fee(e: Env, new_bps: u32) {
        require_admin(&e);
        if new_bps > 5000 {
            panic_with_error!((&e), Error::InvalidBps);
        }
        let old_bps = storage::get_protocol_fee_bps(&e);
        storage::set_protocol_fee_bps(&e, new_bps);
        events::fee_updated(&e, old_bps, new_bps);
    }

    pub fn pause(e: Env) {
        require_admin(&e);
        storage::set_paused(&e, true);
        events::contract_paused(&e);
    }

    pub fn unpause(e: Env) {
        require_admin(&e);
        storage::set_paused(&e, false);
        events::contract_unpaused(&e);
    }

    pub fn list_asset(
        e: Env,
        author: Address,
        base_price: i128,
        currency: Symbol,
        category: Symbol,
        license_tiers: Vec<LicenseTier>,
        derivative_royalty_bps: u32,
        parent_asset_id: Option<u64>,
        metadata_uri: Symbol,
    ) -> u64 {
        author.require_auth();
        require_not_paused(&e);

        if base_price <= 0 {
            panic_with_error!((&e), Error::InvalidPrice);
        }
        if derivative_royalty_bps > 1000 {
            panic_with_error!((&e), Error::DerivativeRoyaltyExceedsLimit);
        }
        if license_tiers.len() > 10 {
            panic_with_error!((&e), Error::MaxLicenseTiersExceeded);
        }

        let asset_id = storage::increment_asset_count(&e);

        let asset = AssetRecord {
            asset_id,
            author,
            base_price,
            currency,
            category,
            license_tiers,
            derivative_royalty_bps,
            parent_asset_id,
            metadata_uri,
            status: AssetStatus::Active,
            protocol_fee_bps: storage::get_protocol_fee_bps(&e),
            created_at: e.ledger().timestamp() as u32,
        };

        storage::set_asset(&e, &asset);
        events::asset_listed(&e, &asset);
        asset_id
    }

    pub fn list_derivative(
        e: Env,
        author: Address,
        parent_asset_id: u64,
        base_price: i128,
        currency: Symbol,
        category: Symbol,
        license_tiers: Vec<LicenseTier>,
        derivative_royalty_bps: u32,
        metadata_uri: Symbol,
    ) -> u64 {
        author.require_auth();
        require_not_paused(&e);

        let parent = storage::get_asset(&e, &parent_asset_id);
        match parent {
            None => panic_with_error!((&e), Error::AssetNotFound),
            Some(p) => {
                if p.status != AssetStatus::Active {
                    panic_with_error!((&e), Error::AssetNotActive);
                }
                if derivative_royalty_bps > p.derivative_royalty_bps {
                    panic_with_error!((&e), Error::DerivativeRoyaltyExceedsLimit);
                }
            }
        }

        if base_price <= 0 {
            panic_with_error!((&e), Error::InvalidPrice);
        }
        if license_tiers.len() > 10 {
            panic_with_error!((&e), Error::MaxLicenseTiersExceeded);
        }

        let asset_id = storage::increment_asset_count(&e);

        let asset = AssetRecord {
            asset_id,
            author,
            base_price,
            currency,
            category,
            license_tiers,
            derivative_royalty_bps,
            parent_asset_id: Some(parent_asset_id),
            metadata_uri,
            status: AssetStatus::Active,
            protocol_fee_bps: storage::get_protocol_fee_bps(&e),
            created_at: e.ledger().timestamp() as u32,
        };

        storage::set_asset(&e, &asset);
        storage::set_derivative_chain(&e, &asset_id, &parent_asset_id);
        events::derivative_listed(&e, asset_id, parent_asset_id, &asset.author);
        asset_id
    }

    pub fn buy_asset(e: Env, buyer: Address, asset_id: u64, license_tier_name: Symbol) {
        buyer.require_auth();
        require_not_paused(&e);

        let asset = match storage::get_asset(&e, &asset_id) {
            Some(a) => a,
            None => panic_with_error!((&e), Error::AssetNotFound),
        };

        if asset.status != AssetStatus::Active {
            panic_with_error!((&e), Error::AssetNotActive);
        }
        if asset.author == buyer {
            panic_with_error!((&e), Error::CannotBuyOwnAsset);
        }

        let tier = find_license_tier(&asset.license_tiers, &license_tier_name)
            .unwrap_or_else(|| panic_with_error!((&e), Error::LicenseTierNotFound));

        let price = calculate_price(&asset, &tier);
        let platform_fee = (price * asset.protocol_fee_bps as i128) / 10_000;
        let royalty = if asset.parent_asset_id.is_some() {
            (price * asset.derivative_royalty_bps as i128) / 10_000
        } else {
            0
        };

        // In production: transfer tokens here via token contract
        // For now: record the sale
        let sale_id = storage::increment_sale_count(&e);
        let sale = SaleRecord {
            sale_id,
            asset_id,
            buyer: buyer.clone(),
            license_tier: license_tier_name,
            price,
            parent_sale_id: None,
            royalty_paid: royalty,
            platform_fee,
            timestamp: e.ledger().timestamp() as u32,
        };

        storage::set_sale(&e, &sale);
        storage::add_sale_to_asset(&e, &asset_id, &sale_id);
        storage::set_license_verification(&e, &asset_id, &buyer);

        // If derivative: pay royalty to parent author
        if let Some(parent_id) = asset.parent_asset_id {
            if royalty > 0 {
                if let Some(parent_asset) = storage::get_asset(&e, &parent_id) {
                    events::royalty_paid(&e, asset_id, sale_id, &parent_asset.author, royalty);
                }
            }
        }

        events::asset_sold(&e, asset_id, &buyer, sale_id, price);
    }

    pub fn create_offer(
        e: Env,
        offerer: Address,
        asset_id: u64,
        amount: i128,
        token: Symbol,
    ) -> u64 {
        offerer.require_auth();
        require_not_paused(&e);

        let asset = match storage::get_asset(&e, &asset_id) {
            Some(a) => a,
            None => panic_with_error!((&e), Error::AssetNotFound),
        };

        if asset.status != AssetStatus::Active {
            panic_with_error!((&e), Error::AssetNotActive);
        }
        if asset.author == offerer {
            panic_with_error!((&e), Error::CannotOfferOwnAsset);
        }
        if amount <= 0 {
            panic_with_error!((&e), Error::InvalidPrice);
        }

        let offer_id = storage::increment_offer_count(&e);
        let offer = Offer {
            offer_id,
            asset_id,
            offerer: offerer.clone(),
            amount,
            token,
            status: OfferStatus::Pending,
            created_at: e.ledger().timestamp() as u32,
        };

        storage::set_offer(&e, &offer);
        storage::add_offer_to_asset(&e, &asset_id, &offer_id);
        storage::add_offer_to_offerer(&e, &offerer, &offer_id);

        events::offer_created(&e, offer_id, asset_id, &offerer);
        offer_id
    }

    pub fn accept_offer(e: Env, asset_owner: Address, offer_id: u64) {
        asset_owner.require_auth();
        require_not_paused(&e);

        let offer = match storage::get_offer(&e, &offer_id) {
            Some(o) => o,
            None => panic_with_error!((&e), Error::OfferNotFound),
        };

        if offer.status != OfferStatus::Pending {
            panic_with_error!((&e), Error::OfferNotPending);
        }

        let asset = match storage::get_asset(&e, &offer.asset_id) {
            Some(a) => a,
            None => panic_with_error!((&e), Error::AssetNotFound),
        };

        if asset.author != asset_owner {
            panic_with_error!((&e), Error::Unauthorized);
        }

        let platform_fee = (offer.amount * asset.protocol_fee_bps as i128) / 10_000;
        let royalty = if asset.parent_asset_id.is_some() {
            (offer.amount * asset.derivative_royalty_bps as i128) / 10_000
        } else {
            0
        };

        // Record the sale
        let sale_id = storage::increment_sale_count(&e);
        let sale = SaleRecord {
            sale_id,
            asset_id: offer.asset_id,
            buyer: offer.offerer.clone(),
            license_tier: Symbol::new(&e, "offer"),
            price: offer.amount,
            parent_sale_id: None,
            royalty_paid: royalty,
            platform_fee,
            timestamp: e.ledger().timestamp() as u32,
        };

        storage::set_sale(&e, &sale);
        storage::add_sale_to_asset(&e, &offer.asset_id, &sale_id);
        storage::set_license_verification(&e, &offer.asset_id, &offer.offerer);

        if let Some(parent_id) = asset.parent_asset_id {
            if royalty > 0 {
                if let Some(parent_asset) = storage::get_asset(&e, &parent_id) {
                    events::royalty_paid(
                        &e,
                        offer.asset_id,
                        sale_id,
                        &parent_asset.author,
                        royalty,
                    );
                }
            }
        }

        let offer_asset_id = offer.asset_id;
        let offer_amount = offer.amount;
        let mut updated_offer = offer;
        updated_offer.status = OfferStatus::Accepted;
        storage::set_offer(&e, &updated_offer);

        events::offer_accepted(&e, offer_id, offer_asset_id);
        events::asset_sold(
            &e,
            offer_asset_id,
            &updated_offer.offerer,
            sale_id,
            offer_amount,
        );
    }

    pub fn reject_offer(e: Env, asset_owner: Address, offer_id: u64) {
        asset_owner.require_auth();

        let offer = match storage::get_offer(&e, &offer_id) {
            Some(o) => o,
            None => panic_with_error!((&e), Error::OfferNotFound),
        };

        if offer.status != OfferStatus::Pending {
            panic_with_error!((&e), Error::OfferNotPending);
        }

        let asset = match storage::get_asset(&e, &offer.asset_id) {
            Some(a) => a,
            None => panic_with_error!((&e), Error::AssetNotFound),
        };

        if asset.author != asset_owner {
            panic_with_error!((&e), Error::Unauthorized);
        }

        let mut updated_offer = offer;
        updated_offer.status = OfferStatus::Rejected;
        storage::set_offer(&e, &updated_offer);

        events::offer_rejected(&e, offer_id, updated_offer.asset_id);
    }

    pub fn withdraw_offer(e: Env, offerer: Address, offer_id: u64) {
        offerer.require_auth();

        let offer = match storage::get_offer(&e, &offer_id) {
            Some(o) => o,
            None => panic_with_error!((&e), Error::OfferNotFound),
        };

        if offer.status != OfferStatus::Pending {
            panic_with_error!((&e), Error::OfferNotPending);
        }
        if offer.offerer != offerer {
            panic_with_error!((&e), Error::Unauthorized);
        }

        let mut updated_offer = offer;
        updated_offer.status = OfferStatus::Withdrawn;
        storage::set_offer(&e, &updated_offer);

        events::offer_withdrawn(&e, offer_id, updated_offer.asset_id);
    }

    pub fn delist_asset(e: Env, owner: Address, asset_id: u64) {
        owner.require_auth();

        let mut asset = match storage::get_asset(&e, &asset_id) {
            Some(a) => a,
            None => panic_with_error!((&e), Error::AssetNotFound),
        };

        if asset.author != owner {
            panic_with_error!((&e), Error::Unauthorized);
        }
        if asset.status == AssetStatus::Delisted {
            panic_with_error!((&e), Error::AssetAlreadyDelisted);
        }

        asset.status = AssetStatus::Delisted;
        storage::set_asset(&e, &asset);
        events::asset_delisted(&e, asset_id);
    }

    pub fn verify_license(e: Env, asset_id: u64, buyer: Address) -> bool {
        storage::has_license(&e, &asset_id, &buyer)
    }

    pub fn get_derivative_chain(e: Env, asset_id: u64) -> Vec<u64> {
        storage::get_full_chain(&e, &asset_id)
    }

    pub fn get_asset(e: Env, asset_id: u64) -> Option<AssetRecord> {
        storage::get_asset(&e, &asset_id)
    }

    pub fn get_sale(e: Env, sale_id: u64) -> Option<SaleRecord> {
        storage::get_sale(&e, &sale_id)
    }

    pub fn get_offer(e: Env, offer_id: u64) -> Option<Offer> {
        storage::get_offer(&e, &offer_id)
    }

    pub fn get_asset_count(e: Env) -> u64 {
        storage::get_asset_count(&e)
    }

    pub fn get_sale_count(e: Env) -> u64 {
        storage::get_sale_count(&e)
    }

    pub fn get_protocol_fee_bps(e: Env) -> u32 {
        storage::get_protocol_fee_bps(&e)
    }
}

fn find_license_tier(tiers: &Vec<LicenseTier>, name: &Symbol) -> Option<LicenseTier> {
    for i in 0..tiers.len() {
        let tier = tiers.get_unchecked(i);
        if tier.name == *name {
            return Some(tier);
        }
    }
    None
}

fn calculate_price(asset: &AssetRecord, tier: &LicenseTier) -> i128 {
    (asset.base_price * tier.price_bps as i128) / 10_000
}
