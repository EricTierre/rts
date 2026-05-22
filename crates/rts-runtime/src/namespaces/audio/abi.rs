//! `audio` namespace — ABI registration.

use crate::abi::{AbiType, MemberKind, NamespaceMember, NamespaceSpec};

pub const MEMBERS: &[NamespaceMember] = &[
    NamespaceMember {
        name: "tone",
        kind: MemberKind::Function,
        symbol: "__RTS_FN_NS_AUDIO_TONE",
        args: &[AbiType::F64, AbiType::I64],
        returns: AbiType::Void,
        doc: "Toca uma sine wave de `freq` Hz por `ms` milissegundos (bloqueante).",
        ts_signature: "tone(freq: number, ms: number): void",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "play_tone",
        kind: MemberKind::Function,
        symbol: "__RTS_FN_NS_AUDIO_PLAY_TONE",
        args: &[AbiType::F64, AbiType::I64],
        returns: AbiType::Void,
        doc: "Dispara um tom de `freq` Hz por `ms` ms e retorna imediato. Mono-voz: tom anterior eh substituido se ainda estiver tocando.",
        ts_signature: "play_tone(freq: number, ms: number): void",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "tone_all_devices",
        kind: MemberKind::Function,
        symbol: "__RTS_FN_NS_AUDIO_TONE_ALL_DEVICES",
        args: &[AbiType::F64, AbiType::I64],
        returns: AbiType::Void,
        doc: "Itera por todos os outputs disponiveis, tocando `freq` Hz por `ms` ms em cada um. Util pra debug.",
        ts_signature: "tone_all_devices(freq: number, ms_each: number): void",
        intrinsic: None,
        pure: false,
    },
];

pub const SPEC: NamespaceSpec = NamespaceSpec {
    name: "audio",
    doc: "Audio output via cpal (POC: sintese bloqueante).",
    members: MEMBERS,
};
