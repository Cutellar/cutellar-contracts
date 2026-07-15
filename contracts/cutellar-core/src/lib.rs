#![no_std]
#![allow(clippy::too_many_arguments)]

mod contract;
mod events;
mod storage;
mod types;

pub use contract::*;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{symbol_short, testutils::Address as _, vec, Address, Env};

    fn create_tiers(e: &Env) -> soroban_sdk::Vec<LicenseTier> {
        vec![
            e,
            LicenseTier {
                name: symbol_short!("personal"),
                price_bps: 10000,
                max_uses: None,
                duration_days: None,
                usage_rights: symbol_short!("personal"),
            },
            LicenseTier {
                name: symbol_short!("commerc"),
                price_bps: 20000,
                max_uses: Some(100),
                duration_days: Some(365),
                usage_rights: symbol_short!("commerc"),
            },
        ]
    }

    fn init_contract(env: &Env) -> (Address, CutellarContractClient<'_>) {
        env.mock_all_auths();
        let admin = Address::generate(env);
        let contract_id = env.register(CutellarContract, ());
        let client = CutellarContractClient::new(env, &contract_id);
        client.initialize(&admin, &1500);
        (admin, client)
    }

    fn list_test_asset(
        client: &CutellarContractClient,
        author: &Address,
        tiers: &soroban_sdk::Vec<LicenseTier>,
    ) -> u64 {
        client.list_asset(
            author,
            &1000,
            &symbol_short!("USDC"),
            &symbol_short!("font"),
            tiers,
            &500,
            &None,
            &symbol_short!("ipfs_abc"),
        )
    }

    #[test]
    fn test_initialize() {
        let env = Env::default();
        let (_, client) = init_contract(&env);
        assert_eq!(client.get_protocol_fee_bps(), 1500);
        assert_eq!(client.get_asset_count(), 0);
    }

    #[test]
    fn test_cannot_double_initialize() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let contract_id = env.register(CutellarContract, ());
        let client = CutellarContractClient::new(&env, &contract_id);
        client.initialize(&admin, &1500);
        let result = client.try_initialize(&admin, &1500);
        assert!(result.is_err());
    }

    #[test]
    fn test_list_asset() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);

        assert_eq!(asset_id, 1);
        assert_eq!(client.get_asset_count(), 1);

        let asset = client.get_asset(&asset_id).unwrap();
        assert_eq!(asset.author, author);
        assert_eq!(asset.base_price, 1000);
        assert_eq!(asset.derivative_royalty_bps, 500);
        assert_eq!(asset.status, AssetStatus::Active);
    }

    #[test]
    fn test_buy_asset() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let buyer = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);
        client.buy_asset(&buyer, &asset_id, &symbol_short!("personal"));

        assert!(client.verify_license(&asset_id, &buyer));
        assert_eq!(client.get_sale_count(), 1);
    }

    #[test]
    fn test_cannot_buy_own_asset() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);
        let result = client.try_buy_asset(&author, &asset_id, &symbol_short!("personal"));
        assert!(result.is_err());
    }

    #[test]
    fn test_create_and_accept_offer() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let buyer = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);
        let offer_id = client.create_offer(&buyer, &asset_id, &800, &symbol_short!("USDC"));
        assert_eq!(offer_id, 1);

        client.accept_offer(&author, &offer_id);

        let offer = client.get_offer(&offer_id).unwrap();
        assert_eq!(offer.status, OfferStatus::Accepted);
        assert!(client.verify_license(&asset_id, &buyer));
    }

    #[test]
    fn test_reject_offer() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let buyer = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);
        let offer_id = client.create_offer(&buyer, &asset_id, &800, &symbol_short!("USDC"));

        client.reject_offer(&author, &offer_id);

        let offer = client.get_offer(&offer_id).unwrap();
        assert_eq!(offer.status, OfferStatus::Rejected);
        assert!(!client.verify_license(&asset_id, &buyer));
    }

    #[test]
    fn test_withdraw_offer() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let buyer = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);
        let offer_id = client.create_offer(&buyer, &asset_id, &800, &symbol_short!("USDC"));

        client.withdraw_offer(&buyer, &offer_id);

        let offer = client.get_offer(&offer_id).unwrap();
        assert_eq!(offer.status, OfferStatus::Withdrawn);
    }

    #[test]
    fn test_delist_asset() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let tiers = create_tiers(&env);

        let asset_id = list_test_asset(&client, &author, &tiers);
        client.delist_asset(&author, &asset_id);

        let asset = client.get_asset(&asset_id).unwrap();
        assert_eq!(asset.status, AssetStatus::Delisted);
    }

    #[test]
    fn test_list_derivative() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author = Address::generate(&env);
        let deriv_author = Address::generate(&env);
        let tiers = create_tiers(&env);

        let parent_id = list_test_asset(&client, &author, &tiers);
        let deriv_id = client.list_derivative(
            &deriv_author,
            &parent_id,
            &500,
            &symbol_short!("USDC"),
            &symbol_short!("font"),
            &tiers,
            &300,
            &symbol_short!("ipfs_def"),
        );

        let deriv = client.get_asset(&deriv_id).unwrap();
        assert_eq!(deriv.parent_asset_id, Some(parent_id));
        assert_eq!(deriv.derivative_royalty_bps, 300);

        let chain = client.get_derivative_chain(&deriv_id);
        assert_eq!(chain.len(), 2);
        assert_eq!(chain.get_unchecked(0), parent_id);
        assert_eq!(chain.get_unchecked(1), deriv_id);
    }

    #[test]
    fn test_pause_unpause() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        client.pause();
        let author = Address::generate(&env);
        let tiers = create_tiers(&env);

        let result = client.try_list_asset(
            &author,
            &1000,
            &symbol_short!("USDC"),
            &symbol_short!("font"),
            &tiers,
            &500,
            &None,
            &symbol_short!("ipfs_abc"),
        );
        assert!(result.is_err());

        client.unpause();
        let asset_id = list_test_asset(&client, &author, &tiers);
        assert_eq!(asset_id, 1);
    }

    #[test]
    fn test_set_fee() {
        let env = Env::default();
        let (_, client) = init_contract(&env);
        client.set_fee(&2000);
        assert_eq!(client.get_protocol_fee_bps(), 2000);
    }

    #[test]
    fn test_invalid_bps() {
        let env = Env::default();
        let (_, client) = init_contract(&env);
        let result = client.try_set_fee(&6000);
        assert!(result.is_err());
    }

    #[test]
    fn test_full_derivative_chain() {
        let env = Env::default();
        env.mock_all_auths();
        let (_, client) = init_contract(&env);
        let author1 = Address::generate(&env);
        let author2 = Address::generate(&env);
        let author3 = Address::generate(&env);
        let tiers = create_tiers(&env);

        let id1 = list_test_asset(&client, &author1, &tiers);
        let id2 = client.list_derivative(
            &author2,
            &id1,
            &800,
            &symbol_short!("USDC"),
            &symbol_short!("font"),
            &tiers,
            &300,
            &symbol_short!("ipfs_2"),
        );
        let id3 = client.list_derivative(
            &author3,
            &id2,
            &600,
            &symbol_short!("USDC"),
            &symbol_short!("font"),
            &tiers,
            &200,
            &symbol_short!("ipfs_3"),
        );

        let chain = client.get_derivative_chain(&id3);
        assert_eq!(chain.len(), 3);
        assert_eq!(chain.get_unchecked(0), id1);
        assert_eq!(chain.get_unchecked(1), id2);
        assert_eq!(chain.get_unchecked(2), id3);
    }
}
