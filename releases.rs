// ROCm ABI-node registry, shared by `build.rs` and `bindings_generator`.
//
// Included with `include!` rather than declared as a module so that both
// crates see exactly one list. Keep this file dependency-free.

/// One ABI node: the ROCm release that introduced it and the newest HIP ELF
/// symbol node present in that release.
pub struct AbiNode {
    pub feature: &'static str,
    pub rocm: (u32, u32),
    #[allow(dead_code)]
    pub max_hip_node: (u32, u32),
}

// Feature names use cudarc's arithmetic version code: `major * 1000 +
// minor * 10`, zero-padded to five digits (7.2 -> `rocm-07020`, 7.14 ->
// `rocm-07140`, 10.2 -> `rocm-10020`).
pub const ABI_NODES: &[AbiNode] = &[
    AbiNode {
        feature: "rocm-06040",
        rocm: (6, 4),
        max_hip_node: (6, 4),
    },
    AbiNode {
        feature: "rocm-07000",
        rocm: (7, 0),
        max_hip_node: (6, 5),
    },
    AbiNode {
        feature: "rocm-07020",
        rocm: (7, 2),
        max_hip_node: (7, 2),
    },
    AbiNode {
        feature: "rocm-07140",
        rocm: (7, 14),
        max_hip_node: (7, 14),
    },
    AbiNode {
        feature: "rocm-10000",
        rocm: (10, 0),
        max_hip_node: (7, 15),
    },
    AbiNode {
        feature: "rocm-10010",
        rocm: (10, 1),
        max_hip_node: (10, 1),
    },
    AbiNode {
        feature: "rocm-10020",
        rocm: (10, 2),
        max_hip_node: (7, 18),
    },
];

/// Returns the ABI node for a ROCm release version.
#[allow(dead_code)]
pub fn node_for_rocm(major: u32, minor: u32) -> Option<&'static AbiNode> {
    if (major, minor) < (6, 4) {
        return None;
    }
    ABI_NODES
        .iter()
        .rev()
        .find(|node| (node.rocm.0, node.rocm.1) <= (major, minor))
}

/// Returns the ABI node that first contains the given ROCm release.
#[allow(dead_code)]
pub fn feature_for_rocm(major: u32, minor: u32) -> &'static str {
    ABI_NODES
        .iter()
        .rev()
        .find(|node| (node.rocm.0, node.rocm.1) <= (major, minor))
        .map(|node| node.feature)
        .unwrap_or(ABI_NODES[0].feature)
}

/// Feature suffixes, indexed like [`ABI_NODES`].
const FEATURES_FROM: &[&[&str]] = &[
    &[
        "rocm-06040",
        "rocm-07000",
        "rocm-07020",
        "rocm-07140",
        "rocm-10000",
        "rocm-10010",
        "rocm-10020",
    ],
    &[
        "rocm-07000",
        "rocm-07020",
        "rocm-07140",
        "rocm-10000",
        "rocm-10010",
        "rocm-10020",
    ],
    &[
        "rocm-07020",
        "rocm-07140",
        "rocm-10000",
        "rocm-10010",
        "rocm-10020",
    ],
    &[
        "rocm-07140",
        "rocm-10000",
        "rocm-10010",
        "rocm-10020",
    ],
    &["rocm-10000", "rocm-10010", "rocm-10020"],
    &["rocm-10010", "rocm-10020"],
    &["rocm-10020"],
];

/// Returns the features that expose a symbol introduced at `feature`:
/// that node and every later one.
#[allow(dead_code)]
pub fn features_from(feature: &str) -> &'static [&'static str] {
    let index = ABI_NODES
        .iter()
        .position(|node| node.feature == feature)
        .expect("unknown ABI feature");
    FEATURES_FROM[index]
}
