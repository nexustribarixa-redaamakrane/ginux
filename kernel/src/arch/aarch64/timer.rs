#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocalApicCalibration {
    pub(crate) timer_hz: u64,
    pub(crate) initial_count: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrequencySource {
    ArchitecturalRatio,
    NominalProcessorFrequency,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Capabilities {
    pub(crate) tsc_frequency_hz: Option<u64>,
    pub(crate) frequency_source: FrequencySource,
    pub(crate) hpet_frequency_hz: Option<u64>,
}

pub(crate) fn discover() -> Capabilities {
    Capabilities {
        tsc_frequency_hz: None,
        frequency_source: FrequencySource::Unavailable,
        hpet_frequency_hz: None,
    }
}

pub(crate) fn timestamp_counter() -> u64 {
    // AArch64 generic timer virtual count
    let value: u64;
    unsafe {
        core::arch::asm!("mrs {}, cntvct_el0", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

pub(crate) fn monotonic_frequency() -> Option<u64> {
    let freq: u64;
    unsafe {
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq, options(nomem, nostack, preserves_flags));
    }
    if freq == 0 {
        None
    } else {
        Some(freq)
    }
}

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

static PREEMPT_READY: AtomicBool = AtomicBool::new(false);
static PREEMPT_ARMED: AtomicBool = AtomicBool::new(false);
static PREEMPT_COUNT: AtomicU32 = AtomicU32::new(0);

pub(crate) fn mark_scheduler_preemption_ready() {
    PREEMPT_READY.store(true, Ordering::Release);
}

pub(crate) fn rearm_scheduler_preemption() -> bool {
    if !PREEMPT_READY.load(Ordering::Acquire) {
        return false;
    }
    PREEMPT_ARMED.store(true, Ordering::Release);
    true
}

pub(crate) fn preempt_count() -> u32 {
    PREEMPT_COUNT.load(Ordering::Relaxed)
}

pub(crate) fn arm_linux_wait_timer() -> bool {
    false
}

pub(crate) fn finish_linux_wait_timer() -> bool {
    false
}

pub(crate) fn arm_device_wait_timer(_domain: u64, _request: u64) -> bool {
    false
}

pub(crate) fn arm_network_device_wait_timer(_domain: u64, _request: u64) -> bool {
    false
}

pub(crate) fn arm_packet_wait_timer(_domain: u64, _sequence: u64, _timeout_ms: u64) -> bool {
    false
}

pub(crate) fn device_wait_timed_out(_domain: u64, _request: u64) -> bool {
    false
}

pub(crate) fn device_wait_timeout_count() -> u64 {
    0
}

pub(crate) fn packet_wait_timeout_count() -> u64 {
    0
}

pub(crate) fn packet_wait_timer_is_clear() -> bool {
    true
}

pub(crate) fn packet_wait_timed_out(_domain: u64, _sequence: u64) -> bool {
    false
}

pub(crate) fn finish_device_wait_timer(_domain: u64, _request: u64) -> Option<bool> {
    None
}

pub(crate) fn finish_packet_wait_timer(_domain: u64, _sequence: u64) -> Option<bool> {
    None
}

pub(crate) fn cancel_packet_wait_timer_for_sequence(_sequence: u64) -> bool {
    false
}

pub(crate) fn cancel_packet_wait_timer_for_domain(_domain: u64) -> bool {
    false
}

pub(crate) fn calibrate_local_apic(
    _apic: &super::apic::LocalApic,
    _identity_limit: usize,
) -> Option<LocalApicCalibration> {
    None
}

pub(crate) unsafe fn verify_local_apic_interrupt(
    _local_apic: &super::apic::LocalApic,
    _calibration: &LocalApicCalibration,
) -> bool {
    false
}

pub(crate) unsafe fn verify_device_wait_timeout_interrupt() -> bool {
    false
}

pub(crate) fn arm_scheduler_preemption(
    _apic: &super::apic::LocalApic,
    _calibration: &LocalApicCalibration,
) -> bool {
    false
}
pub(crate) fn finish_scheduler_preemption(_apic: &super::apic::LocalApic) -> bool {
    false
}

static TICKS: AtomicU64 = AtomicU64::new(0);
const TIMER_IRQ: u32 = 27; // virtual timer PPI

pub(crate) fn init() {
    super::gic::enable_irq(TIMER_IRQ);
    let freq = monotonic_frequency().unwrap_or(62_500_000);
    let interval = (freq / 100).max(1); // 10ms
    unsafe {
        core::arch::asm!("msr cntv_tval_el0, {}", in(reg) interval, options(nostack, preserves_flags));
        core::arch::asm!("msr cntv_ctl_el0, {}", in(reg) 1u64, options(nostack, preserves_flags));
        // unmask IRQs
        core::arch::asm!("msr daifclr, #2", options(nomem, nostack, preserves_flags));
    }
}

pub(crate) fn handle_irq() {
    TICKS.fetch_add(1, Ordering::Relaxed);
    if PREEMPT_ARMED.swap(false, Ordering::AcqRel) {
        PREEMPT_COUNT.fetch_add(1, Ordering::Relaxed);
    }
    // Keep preemption armed for the next timer tick while runtime is ready.
    if PREEMPT_READY.load(Ordering::Acquire) {
        PREEMPT_ARMED.store(true, Ordering::Release);
    }
    let freq = monotonic_frequency().unwrap_or(62_500_000);
    let interval = (freq / 100).max(1);
    unsafe {
        core::arch::asm!("msr cntv_tval_el0, {}", in(reg) interval, options(nostack, preserves_flags));
        core::arch::asm!("msr cntv_ctl_el0, {}", in(reg) 1u64, options(nostack, preserves_flags));
    }
}

pub(crate) fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}
