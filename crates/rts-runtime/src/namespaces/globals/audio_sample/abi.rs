//! AudioSample — ABI.

use crate::abi::{AbiType, GlobalClassSpec, MemberKind, NamespaceMember};

pub const MEMBERS: &[NamespaceMember] = &[
    NamespaceMember {
        name: "load",
        kind: MemberKind::StaticMethod,
        symbol: "__RTS_FN_GL_SAMPLE_LOAD",
        args: &[AbiType::StrPtr],
        returns: AbiType::Handle,
        doc: "Carrega um WAV do disco. Retorna AudioSample (0 em erro).",
        ts_signature: "static load(path: string): AudioSample",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "play",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_SAMPLE_PLAY",
        args: &[
            AbiType::Handle,
            AbiType::F64, // volume
            AbiType::F64, // pan
            AbiType::F64, // playback rate
            AbiType::Bool, // loop
        ],
        returns: AbiType::Handle,
        doc: "Toca este sample. Retorna Voice.",
        ts_signature: "play(volume: number, pan: number, rate: number, loop: boolean): Voice",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "playOn",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_SAMPLE_PLAY_ON",
        args: &[
            AbiType::Handle,
            AbiType::U64, // mixer
            AbiType::F64, // volume
            AbiType::F64, // pan
            AbiType::F64, // playback rate
            AbiType::Bool, // loop
        ],
        returns: AbiType::Handle,
        doc: "Toca neste sample em um mixer especifico.",
        ts_signature: "playOn(mixer: Mixer, volume: number, pan: number, rate: number, loop: boolean): Voice",
        intrinsic: None,
        pure: false,
    },
    NamespaceMember {
        name: "durationMs",
        kind: MemberKind::InstanceGetter,
        symbol: "__RTS_FN_GL_SAMPLE_DURATION",
        args: &[AbiType::Handle],
        returns: AbiType::I64,
        doc: "Duracao em ms.",
        ts_signature: "durationMs: number",
        intrinsic: None,
        pure: true,
    },
    NamespaceMember {
        name: "sampleRate",
        kind: MemberKind::InstanceGetter,
        symbol: "__RTS_FN_GL_SAMPLE_RATE",
        args: &[AbiType::Handle],
        returns: AbiType::I64,
        doc: "Sample rate (Hz).",
        ts_signature: "sampleRate: number",
        intrinsic: None,
        pure: true,
    },
    NamespaceMember {
        name: "channels",
        kind: MemberKind::InstanceGetter,
        symbol: "__RTS_FN_GL_SAMPLE_CHANNELS",
        args: &[AbiType::Handle],
        returns: AbiType::I64,
        doc: "Numero de canais.",
        ts_signature: "channels: number",
        intrinsic: None,
        pure: true,
    },
    NamespaceMember {
        name: "free",
        kind: MemberKind::InstanceMethod,
        symbol: "__RTS_FN_GL_SAMPLE_FREE",
        args: &[AbiType::Handle],
        returns: AbiType::Void,
        doc: "Libera memoria do sample.",
        ts_signature: "free(): void",
        intrinsic: None,
        pure: false,
    },
];

pub const AUDIO_SAMPLE_CLASS_SPEC: GlobalClassSpec = GlobalClassSpec {
    name: "AudioSample",
    doc: "Sample PCM carregado de arquivo WAV.",
    members: MEMBERS,
};
