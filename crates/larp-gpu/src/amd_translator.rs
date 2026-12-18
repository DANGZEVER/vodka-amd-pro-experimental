//! Effective AMD shader-translation settings for diagnostics.
//!
//! The translator emits portable host DXIL; the selected D3D12 driver then
//! compiles it for its RDNA device. This report records the AMD-specific
//! choices that affect that path without claiming to emit RDNA machine code.

use crate::vendor::{GpuFamily, HostPolicy, Vendor};
use larp_shader::emit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RdnaGeneration {
    Rdna2,
    Rdna3,
    Rdna4,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmdTranslatorSnapshot {
    pub generation: RdnaGeneration,
    pub device_id: u32,
    pub max_wave: u32,
    pub wave32: bool,
    pub fast_fp: bool,
    pub shader_opt: u32,
    pub float_bits: u32,
    pub join_edges: bool,
    pub loop_exit: bool,
    pub uniform_first_lane: bool,
    pub promoted_cbv_shift: bool,
    pub settings_hash: String,
}

fn generation(family: GpuFamily) -> Option<RdnaGeneration> {
    match family {
        GpuFamily::Rdna2 => Some(RdnaGeneration::Rdna2),
        GpuFamily::Rdna3 => Some(RdnaGeneration::Rdna3),
        GpuFamily::Rdna4 => Some(RdnaGeneration::Rdna4),
        GpuFamily::NvidiaBlackwell | GpuFamily::Other => None,
    }
}

fn snapshot_for(policy: &HostPolicy) -> Option<AmdTranslatorSnapshot> {
    if policy.vendor != Vendor::Amd {
        return None;
    }
    let generation = generation(policy.family)?;
    let settings = emit::effective_settings();
    let settings_hash = blake3::Hash::from_bytes(emit::key::settings_hash(&settings))
        .to_hex()
        .to_string();
    Some(AmdTranslatorSnapshot {
        generation,
        device_id: policy.device_id,
        max_wave: settings.max_wave,
        wave32: settings.wave32,
        fast_fp: emit::fast_fp_enabled(),
        shader_opt: settings.shader_opt,
        float_bits: settings.float_bits,
        join_edges: settings.facts.join_edges,
        loop_exit: settings.facts.loop_exit,
        uniform_first_lane: settings.facts.uniform_first_lane,
        promoted_cbv_shift: settings.facts.promoted_cbv_shift,
        settings_hash,
    })
}

/// Returns the effective translation settings after AMD adapter selection.
pub fn snapshot() -> Option<AmdTranslatorSnapshot> {
    snapshot_for(crate::vendor::policy())
}

pub(crate) fn log_selected(policy: &HostPolicy) {
    let Some(report) = snapshot_for(policy) else {
        return;
    };
    tracing::info!(
        generation = ?report.generation,
        device_id = format_args!("{:#06x}", report.device_id),
        max_wave = report.max_wave,
        wave32 = report.wave32,
        fast_fp = report.fast_fp,
        shader_opt = format_args!("{:#06x}", report.shader_opt),
        float_bits = report.float_bits,
        join_edges = report.join_edges,
        loop_exit = report.loop_exit,
        uniform_first_lane = report.uniform_first_lane,
        promoted_cbv_shift = report.promoted_cbv_shift,
        settings_hash = %report.settings_hash,
        "AMD translator: effective configuration"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_only_supported_rdna_generations() {
        assert_eq!(generation(GpuFamily::Rdna2), Some(RdnaGeneration::Rdna2));
        assert_eq!(generation(GpuFamily::Rdna3), Some(RdnaGeneration::Rdna3));
        assert_eq!(generation(GpuFamily::Rdna4), Some(RdnaGeneration::Rdna4));
        assert_eq!(generation(GpuFamily::NvidiaBlackwell), None);
        assert_eq!(generation(GpuFamily::Other), None);
    }
}
