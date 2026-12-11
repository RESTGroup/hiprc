// ABI-node registry for the ROCm and DTK toolkit lines, shared by `build.rs`
// and `bindings_generator`. Included with `include!` rather than declared as a
// module so that both crates see exactly one list. Keep this file
// dependency-free.

/// Toolkit family. ROCm and DTK release on independent version axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AbiFamily {
    Rocm,
    Dtk,
}

impl AbiFamily {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rocm => "rocm",
            Self::Dtk => "dtk",
        }
    }
}

/// One ABI node: the toolkit release that introduced it and the newest HIP ELF
/// symbol node present in that release.
pub struct AbiNode {
    pub family: AbiFamily,
    pub feature: &'static str,
    pub version: (u32, u32),
    #[allow(dead_code)]
    pub max_hip_node: (u32, u32),
}

// Feature names use cudarc's arithmetic version code: `major * 1000 +
// minor * 10`, zero-padded to five digits (7.2 -> `rocm-07020`, 7.14 ->
// `rocm-07140`, 10.2 -> `rocm-10020`; DTK 26.04 -> `dtk-26040`).
pub const ROCM_NODES: &[AbiNode] = &[
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-06040",
        version: (6, 4),
        max_hip_node: (6, 4),
    },
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-07000",
        version: (7, 0),
        max_hip_node: (6, 5),
    },
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-07020",
        version: (7, 2),
        max_hip_node: (7, 2),
    },
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-07140",
        version: (7, 14),
        max_hip_node: (7, 14),
    },
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-10000",
        version: (10, 0),
        max_hip_node: (7, 15),
    },
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-10010",
        version: (10, 1),
        max_hip_node: (10, 1),
    },
    AbiNode {
        family: AbiFamily::Rocm,
        feature: "rocm-10020",
        version: (10, 2),
        max_hip_node: (7, 18),
    },
];

// DTK is Hygon's DCU Toolkit. Its release version is independent from the HIP
// API version it packages: DTK 25.04/26.04 carry HIP 6.3 headers, DTK 26.10
// carries HIP 7.2 headers. Patch releases share their minor node.
pub const DTK_NODES: &[AbiNode] = &[
    AbiNode {
        family: AbiFamily::Dtk,
        feature: "dtk-25040",
        version: (25, 4),
        max_hip_node: (6, 3),
    },
    AbiNode {
        family: AbiFamily::Dtk,
        feature: "dtk-26040",
        version: (26, 4),
        max_hip_node: (6, 3),
    },
    AbiNode {
        family: AbiFamily::Dtk,
        feature: "dtk-26100",
        version: (26, 10),
        max_hip_node: (7, 2),
    },
];

/// Returns the ABI nodes of one toolkit family, oldest first.
pub fn nodes(family: AbiFamily) -> &'static [AbiNode] {
    match family {
        AbiFamily::Rocm => ROCM_NODES,
        AbiFamily::Dtk => DTK_NODES,
    }
}

/// Returns the number of ABI features across both families.
#[allow(dead_code)]
pub fn feature_count() -> usize {
    ROCM_NODES.len() + DTK_NODES.len()
}

/// Returns the ABI node for a toolkit release version.
///
/// Versions below the family floor have no node; a newer minor maps to the
/// newest node not newer than it.
#[allow(dead_code)]
pub fn node_for(family: AbiFamily, major: u32, minor: u32) -> Option<&'static AbiNode> {
    let family_nodes = nodes(family);
    if (major, minor) < family_nodes.first()?.version {
        return None;
    }
    family_nodes
        .iter()
        .rev()
        .find(|node| node.version <= (major, minor))
}

/// Returns the ABI node that first contains the given toolkit release.
#[allow(dead_code)]
pub fn feature_for(family: AbiFamily, major: u32, minor: u32) -> &'static str {
    node_for(family, major, minor)
        .unwrap_or_else(|| &nodes(family)[0])
        .feature
}

/// Returns the features that expose a symbol introduced at `feature`:
/// that node and every later node of the same family.
#[allow(dead_code)]
pub fn features_from(family: AbiFamily, feature: &str) -> Vec<&'static str> {
    let family_nodes = nodes(family);
    let index = family_nodes
        .iter()
        .position(|node| node.feature == feature)
        .unwrap_or_else(|| panic!("unknown {} ABI feature `{feature}`", family.label()));
    family_nodes[index..]
        .iter()
        .map(|node| node.feature)
        .collect()
}

/// Returns the family that owns a feature name.
#[allow(dead_code)]
pub fn family_of_feature(feature: &str) -> Option<AbiFamily> {
    ROCM_NODES
        .iter()
        .chain(DTK_NODES)
        .find(|node| node.feature == feature)
        .map(|node| node.family)
}

/// Returns whether `feature` is the newest ABI node of its family.
#[allow(dead_code)]
pub fn is_newest_node(feature: &str) -> bool {
    family_of_feature(feature).is_some_and(|family| {
        nodes(family)
            .last()
            .is_some_and(|node| node.feature == feature)
    })
}
