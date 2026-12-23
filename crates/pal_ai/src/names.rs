//! Original handles for bots (the sim or the app may use them for display).
/// Handle-style names, all invented for this game.
pub const NAMES: [&str; 100] = [
    "TideRunner", "copperkettle", "Marlowe_7", "saltglass", "Wrenfield", "null_harbor", "Dunewick", "OtterProtocol", "brineface", "KiteString",
    "mosswire", "LowTideLou", "Ferrule", "gravelpit", "Ostrander", "sextant_sam", "Quillfeather", "rustbelle", "Pelagic", "TarpAndTwine",
    "halfknot", "Beaconette", "driftwould", "Corrigan88", "tin_lantern", "Skerrywise", "Umberjack", "plumbline", "SaltAndSolder", "vesperlight",
    "Gantry", "mudlark_mo", "Tarnhelm", "ropewalk", "Isobar", "KelpDealer", "northbynora", "Rivetette", "sundog", "Cistern",
    "barnacle_bea", "Hatchling", "ohm_sweet_ohm", "Fathomless", "zinc", "Trawlermate", "Pinegrove", "slackwater", "Bramblejack", "echo_sounder",
    "Culvert", "Marigold9", "steamwhistle", "Ledgerline", "windrose", "Okapi_Jones", "Torquewrench", "palletking", "Driftnet", "Sablefin",
    "canvas_and_oak", "Mizzen", "GullibleGull", "Hollowreed", "transit_tess", "Buoyant", "ironmonger", "Lagoonatic", "PebbleDash", "Solstice_Sy",
    "crosswind", "Tidewrack", "AnchorSteph", "mapcase", "Flotsamantha", "jetsam", "Cloudberry", "Ratchet_Rae", "quaymaster", "Longspur",
    "benchmark_ben", "Foghorn_Fi", "Theodolite", "saltbox", "Emberly", "Winchester_Wyn", "harborlight", "Cobbler", "Pontoon", "switchgrass",
    "Meridian_Mae", "oxbow", "Turnbuckle", "Sandbar_Sid", "graphite", "Lodestone", "tackle_box", "Estuary", "Bollard", "Yonderly",
];
#[cfg(test)]
mod t { #[test] fn unique_and_short() { let s: std::collections::HashSet<_> = super::NAMES.iter().collect(); assert_eq!(s.len(), super::NAMES.len()); assert!(super::NAMES.iter().all(|n| n.len() <= 16)); } }
