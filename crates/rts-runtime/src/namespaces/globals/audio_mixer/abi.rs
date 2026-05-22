//! Mixer global class — ABI.

use crate::abi::{AbiType, GlobalClassSpec, MemberKind, NamespaceMember};

pub const MEMBERS: &[NamespaceMember] = &[
    NamespaceMember {
        name: "new",
        kind: MemberKind::Constructor,
        symbol: "__RTS_FN_GL_MIXER_NEW",
        args: &[],
        returns: AbiType::Handle,
        doc: "Cria um novo mixer bus.",
        ts_signature: "new Mixer(): Mixer",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "setVolume",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_MIXER_SET_VOLUME",
        args: &[AbiType::Handle, AbiType::F64],
        returns: AbiType::Void,
        doc: "Volume do bus (0..1).",
        ts_signature: "setVolume(v: number): void",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "setPan",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_MIXER_SET_PAN",
        args: &[AbiType::Handle, AbiType::F64],
        returns: AbiType::Void,
        doc: "Pan do bus (-1..1).",
        ts_signature: "setPan(p: number): void",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "setMute",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_MIXER_SET_MUTE",
        args: &[AbiType::Handle, AbiType::Bool],
        returns: AbiType::Void,
        doc: "Liga/desliga mute.",
        ts_signature: "setMute(m: boolean): void",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "stopAll",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_MIXER_STOP_ALL",
        args: &[AbiType::Handle, AbiType::I64],
        returns: AbiType::Void,
        doc: "Para todas as vozes do bus com fade opcional.",
        ts_signature: "stopAll(fadeMs: number): void",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "voiceCount",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_MIXER_VOICE_COUNT",
        args: &[AbiType::Handle],
        returns: AbiType::I64,
        doc: "Vozes ativas neste bus.",
        ts_signature: "voiceCount(): number",
        intrinsic: None,
        pure: true,
    },
];

pub const MIXER_CLASS_SPEC: GlobalClassSpec = GlobalClassSpec {
    name: "Mixer",
    doc: "Bus de audio que agrupa vozes (volume/pan/mute compartilhado).",
    members: MEMBERS,
};
