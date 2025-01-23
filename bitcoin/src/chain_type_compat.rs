use cfg_if::cfg_if;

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

// pub const HRP_BTC_MAINNET: &str = "bc";
// pub const HRP_BTC_TESTNET: &str = "tb";
// pub const HRP_BTC_REGNET: &str = "bcrt";
// pub const HRP_LTC_MAINNET: &str = "ltc";
// pub const HRP_LTC_TESTNET: &str = "tltc";
// pub const HRP_LTC_REGNET: &str = "bcrt";
// pub const HRP_DOG_MAINNET: &str = "dog1";
// pub const HRP_DOG_TESTNET: &str = "tb";
// pub const HRP_DOG_REGNET: &str = "tn1";

// pub const WIF_BTC_MAINNET: u8 = 0x80;
// pub const WIF_BTC_TESTNET: u8 = 0xEF;
// pub const WIF_BTC_REGNET: u8 = 0;
// pub const WIF_LTC_MAINNET: u8 = 0xB0;
// pub const WIF_LTC_TESTNET: u8 = 0xEF;
// pub const WIF_LTC_REGNET: u8 = 0;
// pub const WIF_DOG_MAINNET: u8 = 0x9E;
// pub const WIF_DOG_TESTNET: u8 = 0xEF;
// pub const WIF_DOG_REGNET: u8 = 0;



cfg_if! {
    if #[cfg(feature = "enable_btc")] {
        pub const HRP_MAINNET: &str = "bc";
        pub const HRP_TESTNET: &str = "tb";
        pub const HRP_REGNET: &str = "bcrt";

        pub const WIF_MAINNET: u8 = 0x80;
        pub const WIF_TESTNET: u8 = 0xEF;
        pub const WIF_REGNET: u8 = 0;
    } else if #[cfg(feature = "enable_ltc")] {
        pub const HRP_MAINNET: &str = "ltc";
        pub const HRP_TESTNET: &str = "tltc";
        pub const HRP_REGNET: &str = "bcrt";

        pub const WIF_MAINNET: u8 = 0xB0;
        pub const WIF_TESTNET: u8 = 0xEF;
        pub const WIF_REGNET: u8 = 0;

    } else if #[cfg(feature = "enable_dog")] {
        pub const HRP_MAINNET: &str = "dog1";
        pub const HRP_TESTNET: &str = "tb";
        pub const HRP_REGNET: &str = "tn1";

        pub const WIF_MAINNET: u8 = 0x9E;
        pub const WIF_TESTNET: u8 = 0xEF;
        pub const WIF_REGNET: u8 = 0;
    } else {
        pub const HRP_MAINNET: &str = "bc";
        pub const HRP_TESTNET: &str = "tb";
        pub const HRP_REGNET: &str = "bcrt";

        pub const WIF_MAINNET: u8 = 0x80;
        pub const WIF_TESTNET: u8 = 0xEF;
        pub const WIF_REGNET: u8 = 0;
    }
}