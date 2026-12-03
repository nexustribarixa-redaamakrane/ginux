#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mode {
    XApic,
    X2Apic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocalApic {
    pub(crate) id: u8,
    pub(crate) mode: Mode,
    pub(crate) physical_base: u64,
}

impl LocalApic {
    pub(crate) fn from_saved(id: u8, mode: Mode, physical_base: u64) -> Option<Self> {
        Some(Self { id, mode, physical_base })
    }

    pub(crate) fn mmio_uses_direct_map(&self) -> bool {
        false
    }

    pub(crate) fn vector_is_idle(&self, _vector: u8) -> bool {
        true
    }
}

pub(crate) fn discover() -> Option<LocalApic> {
    None
}
