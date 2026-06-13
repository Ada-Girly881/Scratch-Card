use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized  = 1,
    NotInitialized      = 2,
    Unauthorized        = 3,
    ZeroAmount          = 4,
    InsufficientRewards = 5,
    InsufficientLiquidity = 6,
    InvalidPrice        = 7,
}
