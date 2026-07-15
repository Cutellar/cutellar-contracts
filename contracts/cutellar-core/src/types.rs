use soroban_sdk::{contracterror, contracttype, Address, Symbol};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotAdmin = 3,
    AssetNotFound = 4,
    AssetNotActive = 5,
    Unauthorized = 6,
    InvalidPrice = 7,
    InvalidLicenseTier = 8,
    LicenseTierNotFound = 9,
    DerivativeRoyaltyExceedsLimit = 10,
    MaxLicenseTiersExceeded = 11,
    SaleNotFound = 12,
    OfferNotFound = 13,
    OfferNotPending = 14,
    CannotBuyOwnAsset = 15,
    CannotOfferOwnAsset = 16,
    InsufficientOfferAmount = 17,
    ContractPaused = 18,
    ReentrancyGuard = 19,
    InvalidBps = 20,
    AssetAlreadyDelisted = 21,
    LicenseAlreadyExpired = 22,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssetStatus {
    Active,
    Sold,
    Delisted,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OfferStatus {
    Pending,
    Accepted,
    Rejected,
    Withdrawn,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct LicenseTier {
    pub name: Symbol,
    pub price_bps: u32,
    pub max_uses: Option<u64>,
    pub duration_days: Option<u32>,
    pub usage_rights: Symbol,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct AssetRecord {
    pub asset_id: u64,
    pub author: Address,
    pub base_price: i128,
    pub currency: Symbol,
    pub category: Symbol,
    pub license_tiers: soroban_sdk::Vec<LicenseTier>,
    pub derivative_royalty_bps: u32,
    pub parent_asset_id: Option<u64>,
    pub metadata_uri: Symbol,
    pub status: AssetStatus,
    pub protocol_fee_bps: u32,
    pub created_at: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct SaleRecord {
    pub sale_id: u64,
    pub asset_id: u64,
    pub buyer: Address,
    pub license_tier: Symbol,
    pub price: i128,
    pub parent_sale_id: Option<u64>,
    pub royalty_paid: i128,
    pub platform_fee: i128,
    pub timestamp: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Offer {
    pub offer_id: u64,
    pub asset_id: u64,
    pub offerer: Address,
    pub amount: i128,
    pub token: Symbol,
    pub status: OfferStatus,
    pub created_at: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Initialized,
    Admin,
    PendingAdmin,
    ProtocolFeeBps,
    IsPaused,
    AssetCount,
    Asset(u64),
    AuthorAssets(Address),
    ActiveAssets,
    SaleCount,
    Sale(u64),
    AssetSales(u64),
    DerivativeChain(u64),
    LicenseVerification(u64, Address),
    OfferCount,
    Offer(u64),
    AssetOffers(u64),
    OffererOffers(Address),
    AssetLock(u64),
    MinPrice,
    MaxPrice,
}
