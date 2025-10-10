use anchor_lang::prelude::*;

// Error codes
#[error_code]
pub enum RwaError {
    #[msg("Unauthorized to create assets")]
    UnauthorizedAssetCreation,
    #[msg("Asset is not active")]
    AssetNotActive,
    #[msg("Asset is not verified")]
    AssetNotVerified,
    #[msg("Compliance not approved")]
    ComplianceNotApproved,
    #[msg("KYC verification required")]
    KycNotCompleted,
    #[msg("Investor accreditation required")]
    AccreditationRequired,
    #[msg("Exceeds maximum supply")]
    ExceedsMaxSupply,
    #[msg("Minimum hold period not met")]
    MinimumHoldPeriodNotMet,
    #[msg("Unauthorized valuation update")]
    UnauthorizedValuation,
    #[msg("Unauthorized compliance action")]
    UnauthorizedComplianceAction,
    #[msg("User profile not active")]
    UserProfileNotActive,
    #[msg("TransferHook is not currently transferring")]
    IsNotCurrentlyTransferring,
    #[msg("Unauthorized custody action")]
    UnauthorizedCustodyOfficer,
    #[msg("Invalid metadata size calculation")]
    InvalidMetadataSize,
}
