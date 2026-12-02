use crate::InputDiagnostics;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Default)]
pub(super) struct Counters {
    pub captured_wheels: AtomicU64,
    pub injected_wheels: AtomicU64,
    pub native_sendinput_calls: AtomicU64,
    pub native_sendinput_total_us: AtomicU64,
    pub native_sendinput_peak_us: AtomicU64,
    pub native_wheel_peak_us: AtomicU64,
    pub source_edge_samples: AtomicU64,
    pub source_edge_candidates: AtomicU64,
    pub source_edge_intent_ready: AtomicU64,
    pub source_enter_committed: AtomicU64,
    pub remote_enter_committed: AtomicU64,
    pub remote_edge_returns: AtomicU64,

    pub native_queue_wait_us: AtomicU64,
    pub native_queue_wait_peak_us: AtomicU64,
    pub native_execution_us: AtomicU64,
    pub native_execution_peak_us: AtomicU64,
    pub native_commands: AtomicU64,
    pub native_pump_slices: AtomicU64,
    pub native_pump_yields: AtomicU64,

    pub mouse_hook_installed: AtomicBool,
    pub keyboard_hook_installed: AtomicBool,
    pub hook_delivery_stalls: AtomicU64,
    pub hook_recoveries: AtomicU64,
    pub hook_recovery_failures: AtomicU64,
    pub raw_registration_repairs: AtomicU64,
    pub raw_registration_failures: AtomicU64,
    pub raw_registration_query_failures: AtomicU64,
    pub raw_registration_mismatches: AtomicU64,
    pub device_removals_ignored: AtomicU64,
    pub physical_mouse_reclaims: AtomicU64,
    pub mouse_jitter_events_ignored: AtomicU64,
    pub protected_physical_keys: AtomicU64,
    pub protected_physical_buttons: AtomicU64,
    pub held_input_recovery_required: AtomicBool,
    pub cursor_overlay_recoveries: AtomicU64,

    pub raw_input_registered: AtomicBool,
    pub per_monitor_dpi: AtomicBool,
    pub receiving: AtomicBool,
    pub cursor_overlay_visible: AtomicBool,
    pub monitor_count: AtomicU64,
    pub virtual_width: AtomicU64,
    pub virtual_height: AtomicU64,
    pub raw_motion_packets: AtomicU64,
    pub raw_absolute_packets: AtomicU64,
    pub captured_moves: AtomicU64,
    pub captured_buttons: AtomicU64,
    pub captured_keys: AtomicU64,
    pub hook_key_events: AtomicU64,
    pub handoff_blocked_by_held: AtomicU64,
    pub stale_keys_reconciled: AtomicU64,
    pub stale_buttons_reconciled: AtomicU64,
    pub held_physical_keys: AtomicU64,
    pub held_physical_buttons: AtomicU64,
    // Encode a snapshot as count + 1 so zero means no message was observed.
    held_inputs_at_suspend: AtomicU64,
    held_inputs_at_resume: AtomicU64,
    pub device_input_resets: AtomicU64,
    pub native_key_reclaims: AtomicU64,
    pub key_up_reclaims_ignored: AtomicU64,
    pub ignored_remote_inputs: AtomicU64,
    pub injected_moves: AtomicU64,
    pub injected_buttons: AtomicU64,
    pub injected_keys: AtomicU64,
    pub injection_failures: AtomicU64,
    pub queue_overflows: AtomicU64,
    pub capture_resets: AtomicU64,
    pub raw_capture_stalls: AtomicU64,
    pub cursor_overlay_activations: AtomicU64,
    pub cursor_overlay_shape_changes: AtomicU64,
    pub cursor_overlay_work_us: AtomicU64,
    pub cursor_overlay_failures: AtomicU64,
}

impl Counters {
    pub(super) fn record_suspend_holds(&self, count: usize) {
        self.held_inputs_at_resume.store(0, Ordering::Relaxed);
        self.held_inputs_at_suspend
            .store(count as u64 + 1, Ordering::Relaxed);
    }

    pub(super) fn record_resume_holds(&self, count: usize) {
        self.held_inputs_at_resume
            .store(count as u64 + 1, Ordering::Relaxed);
    }

    pub fn snapshot(&self, sending: bool) -> InputDiagnostics {
        macro_rules! count {
            ($field:ident) => {
                self.$field.load(Ordering::Relaxed)
            };
        }
        InputDiagnostics {
            captured_wheels: count!(captured_wheels),
            injected_wheels: count!(injected_wheels),
            native_sendinput_calls: count!(native_sendinput_calls),
            native_sendinput_total_us: count!(native_sendinput_total_us),
            native_sendinput_peak_us: count!(native_sendinput_peak_us),
            native_wheel_peak_us: count!(native_wheel_peak_us),
            source_edge_samples: count!(source_edge_samples),
            source_edge_candidates: count!(source_edge_candidates),
            source_edge_intent_ready: count!(source_edge_intent_ready),
            source_enter_committed: count!(source_enter_committed),
            remote_enter_committed: count!(remote_enter_committed),
            remote_edge_returns: count!(remote_edge_returns),

            native_queue_wait_us: count!(native_queue_wait_us),
            native_queue_wait_peak_us: count!(native_queue_wait_peak_us),
            native_execution_us: count!(native_execution_us),
            native_execution_peak_us: count!(native_execution_peak_us),
            native_commands: count!(native_commands),
            native_pump_slices: count!(native_pump_slices),
            native_pump_yields: count!(native_pump_yields),

            mouse_hook_installed: count!(mouse_hook_installed),
            keyboard_hook_installed: count!(keyboard_hook_installed),
            hook_delivery_stalls: count!(hook_delivery_stalls),
            hook_recoveries: count!(hook_recoveries),
            hook_recovery_failures: count!(hook_recovery_failures),
            raw_registration_repairs: count!(raw_registration_repairs),
            raw_registration_failures: count!(raw_registration_failures),
            raw_registration_query_failures: count!(raw_registration_query_failures),
            raw_registration_mismatches: count!(raw_registration_mismatches),
            device_removals_ignored: count!(device_removals_ignored),
            physical_mouse_reclaims: count!(physical_mouse_reclaims),
            mouse_jitter_events_ignored: count!(mouse_jitter_events_ignored),
            protected_physical_keys: count!(protected_physical_keys) as u32,
            protected_physical_buttons: count!(protected_physical_buttons) as u32,
            held_input_recovery_required: count!(held_input_recovery_required),
            cursor_overlay_recoveries: count!(cursor_overlay_recoveries),

            raw_input_registered: count!(raw_input_registered),
            per_monitor_dpi: count!(per_monitor_dpi),
            sending,
            receiving: count!(receiving),
            cursor_overlay_visible: count!(cursor_overlay_visible),
            monitor_count: count!(monitor_count) as u32,
            virtual_width: count!(virtual_width) as u32,
            virtual_height: count!(virtual_height) as u32,
            raw_motion_packets: count!(raw_motion_packets),
            raw_absolute_packets: count!(raw_absolute_packets),
            captured_moves: count!(captured_moves),
            captured_buttons: count!(captured_buttons),
            captured_keys: count!(captured_keys),
            hook_key_events: count!(hook_key_events),
            handoff_blocked_by_held: count!(handoff_blocked_by_held),
            stale_keys_reconciled: count!(stale_keys_reconciled),
            stale_buttons_reconciled: count!(stale_buttons_reconciled),
            held_physical_keys: count!(held_physical_keys) as u32,
            held_physical_buttons: count!(held_physical_buttons) as u32,
            held_inputs_at_suspend: count!(held_inputs_at_suspend).checked_sub(1),
            held_inputs_at_resume: count!(held_inputs_at_resume).checked_sub(1),
            device_input_resets: count!(device_input_resets),
            native_key_reclaims: count!(native_key_reclaims),
            key_up_reclaims_ignored: count!(key_up_reclaims_ignored),
            ignored_remote_inputs: count!(ignored_remote_inputs),
            injected_moves: count!(injected_moves),
            injected_buttons: count!(injected_buttons),
            injected_keys: count!(injected_keys),
            injection_failures: count!(injection_failures),
            queue_overflows: count!(queue_overflows),
            capture_resets: count!(capture_resets),
            raw_capture_stalls: count!(raw_capture_stalls),
            cursor_overlay_activations: count!(cursor_overlay_activations),
            cursor_overlay_shape_changes: count!(cursor_overlay_shape_changes),
            cursor_overlay_work_us: count!(cursor_overlay_work_us),
            cursor_overlay_failures: count!(cursor_overlay_failures),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_hold_counts_distinguish_no_message_from_no_holds() {
        let stats = Counters::default();
        let before_sleep = stats.snapshot(false);
        assert_eq!(before_sleep.held_inputs_at_suspend, None);
        assert_eq!(before_sleep.held_inputs_at_resume, None);

        stats.record_suspend_holds(1);
        stats.record_resume_holds(0);
        let after_wake = stats.snapshot(false);
        assert_eq!(after_wake.held_inputs_at_suspend, Some(1));
        assert_eq!(after_wake.held_inputs_at_resume, Some(0));

        stats.record_suspend_holds(0);
        let next_sleep = stats.snapshot(false);
        assert_eq!(next_sleep.held_inputs_at_suspend, Some(0));
        assert_eq!(next_sleep.held_inputs_at_resume, None);
    }
}
