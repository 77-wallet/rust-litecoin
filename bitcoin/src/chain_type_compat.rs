#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainType {
    BTC,
    LTC,
    DOG,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubNetType {
    Mainnet,
    Testnet,
    Regnet,
}

pub const HRP_BTC_MAINNET: &str = "bc";
pub const HRP_BTC_TESTNET: &str = "tb";
pub const HRP_BTC_REGNET: &str = "bcrt";
pub const HRP_LTC_MAINNET: &str = "ltc";
pub const HRP_LTC_TESTNET: &str = "tltc";
pub const HRP_LTC_REGNET: &str = "bcrt";
pub const HRP_DOG_MAINNET: &str = "dog1";
pub const HRP_DOG_TESTNET: &str = "tb";
pub const HRP_DOG_REGNET: &str = "tn1";

pub const WIF_BTC_MAINNET: u8 = 0x80;
pub const WIF_BTC_TESTNET: u8 = 0xEF;
pub const WIF_BTC_REGNET: u8 = 0;
pub const WIF_LTC_MAINNET: u8 = 0xB0;
pub const WIF_LTC_TESTNET: u8 = 0xEF;
pub const WIF_LTC_REGNET: u8 = 0;
pub const WIF_DOG_MAINNET: u8 = 0xE0;
pub const WIF_DOG_TESTNET: u8 = 0xEF;
pub const WIF_DOG_REGNET: u8 = 0;
