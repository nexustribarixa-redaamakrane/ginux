use super::paging::MmioMapping;
use crate::memory::FrameLease;

const TRANSLATION_FRAME_COUNT: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Capabilities {
    pub(crate) major_version: u8,
    pub(crate) minor_version: u8,
    pub(crate) capability: u64,
    pub(crate) extended_capability: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct InactiveTranslation {
    frames: [Option<FrameLease>; TRANSLATION_FRAME_COUNT],
    bus: u8,
    device: u8,
    function: u8,
    dma_page: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ActiveTranslation {
    register_base: u64,
    mapping: MmioMapping,
    root_table_address: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TranslationActivation {
    Active(ActiveTranslation),
    Inactive,
    RollbackFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DeviceTranslationProfile {
    register_base: u64,
    mapping: MmioMapping,
    capabilities: Capabilities,
    bus: u8,
    device: u8,
    function: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DeviceTranslation {
    inactive: InactiveTranslation,
    active: ActiveTranslation,
    evidence: TranslationEvidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TranslationEvidence {
    table_frames: [Option<FrameLease>; TRANSLATION_FRAME_COUNT],
    dma_frame: Option<FrameLease>,
}

impl DeviceTranslationProfile {
    pub(crate) fn new(
        register_base: u64,
        mapping: MmioMapping,
        capabilities: Capabilities,
        bus: u8,
        device: u8,
        function: u8,
    ) -> Option<Self> {
        Some(Self {
            register_base,
            mapping,
            capabilities,
            bus,
            device,
            function,
        })
    }

    pub(crate) fn matches_source(self, bus: u8, device: u8, function: u8) -> bool {
        self.bus == bus && self.device == device && self.function == function
    }

    pub(crate) fn activate(self, _dma_frame: FrameLease) -> Option<DeviceTranslation> {
        None
    }

    pub(crate) fn is_inactive(&self) -> bool {
        true
    }
}

impl TranslationEvidence {
    pub(crate) fn is_inactive(self) -> bool {
        true
    }
    pub(crate) fn is_retired(self) -> bool {
        true
    }
    pub(crate) fn is_fresh_after(self, _prior: Self) -> bool {
        false
    }
    pub(crate) fn root_table_address(&self) -> u64 {
        0
    }
    pub(crate) fn is_exact(&self, _dma_frame: FrameLease) -> bool {
        false
    }
}

impl ActiveTranslation {
    pub(crate) fn is_active(&self) -> bool {
        false
    }

    pub(crate) fn evidence(&self, _dma_frame: FrameLease) -> Option<TranslationEvidence> {
        None
    }

    pub(crate) fn retire(self) -> bool {
        false
    }

    pub(crate) fn recover_expected_write_fault(
        &self,
        _bus: u8,
        _device: u8,
        _function: u8,
        _fault_address: u64,
    ) -> bool {
        false
    }

    pub(crate) fn finish(self) -> bool {
        false
    }
}

impl DeviceTranslation {
    pub(crate) fn is_active(&self) -> bool {
        false
    }

    pub(crate) fn evidence(&self) -> TranslationEvidence {
        self.evidence
    }

    pub(crate) fn finish(self) -> bool {
        false
    }

    pub(crate) fn is_retired(self) -> bool {
        true
    }

    pub(crate) fn is_fresh_after(self, _prior: Self) -> bool {
        false
    }

    pub(crate) fn root_table_address(&self) -> u64 {
        self.active.root_table_address
    }

    pub(crate) fn is_exact(&self, _dma_frame: FrameLease) -> bool {
        false
    }
}

pub(crate) fn probe(_register_base: u64, _mapping: MmioMapping) -> Option<Capabilities> {
    None
}

pub(crate) fn build_inactive_translation(
    _capabilities: Capabilities,
    _bus: u8,
    _device: u8,
    _function: u8,
    _dma_frame: FrameLease,
) -> Option<InactiveTranslation> {
    None
}

pub(crate) fn activate_translation(
    _register_base: u64,
    _mapping: MmioMapping,
    _capabilities: Capabilities,
    _translation: &InactiveTranslation,
    _dma_frame: FrameLease,
) -> TranslationActivation {
    TranslationActivation::Inactive
}

pub(crate) fn verify_failed_activation_retirement(
    _capabilities: Capabilities,
    _dma_frame: FrameLease,
) -> bool {
    false
}

pub(crate) fn verify_inactive_translation_rejections(
    _capabilities: Capabilities,
    _dma_frame: FrameLease,
) -> bool {
    false
}
