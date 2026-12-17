"""Ordered regeneration steps from each study's reproduction record."""

STEPS = {
    "discovery": (
        "discover expanded project cross scale blind_run linear/discover "
        "coordinates/probe coordinates/edge coordinates/collision audit separate "
        "certify validate scale_audit linear/verify replay sweep"
    ),
    "rule-discovery": (
        "train holdout certificates prices actions recognize relations unhinted "
        "finite observed_train observed_transfer strategy replay"
    ),
    "substrate": (
        "bare/anonymous bare/order discover enclose hidden inhibit challenge "
        "timing tolerance distinct visual replay"
    ),
    "recognition": (
        "bags/trial bags/checks bags/global evaluate blind closedloop feedback "
        "limits contexts boundary clocks handover panel replay"
    ),
    "emergence": (
        "replacement sweep necessity return_path rings distribution mechanism "
        "phase unclocked clock/audit clock/wires clock/switch replay"
    ),
    "compression": "source infer replicate boxes flow verify codec numeric replay",
    "interpretation": "experiment certify refine replicate panel replay",
    "interaction": (
        "census contacts device readout unclocked certify validate returns transport "
        "complete direct access crosscheck information record panel replay"
    ),
    "readiness": (
        "old memory packing circulation entry certify delivery information "
        "change panel compact_panel replay"
    ),
    "law": (
        "count trials laws certify threshold repair local_count local_trials "
        "micro_trials pulses response direct scaling validate information reversal panel replay"
    ),
    "arrow": (
        "relations closed scale discover whole lift certify access implication "
        "information panel replay"
    ),
    "time": (
        "erase unlabeled tree field empty depth controls partitions information "
        "checks roles panel replay"
    ),
    "contradiction": (
        "families clauses checks transport direct information validate rename "
        "interpret replay panel"
    ),
    "continuation": (
        "audit exact propagation deploy controls flow certificate checks "
        "continuous information replay panel"
    ),
}

# Frozen data and hand-authored displays. All other JSON and HTML files
# are outputs. They must be generated in a clean directory on every run.
INPUTS = {
    "discovery": "blind.json ground-truth.json resonance.json",
    "rule-discovery": "labels.json worlds.json",
    "substrate": "milfoil-inquiry.json",
    "recognition": "bags/orbits.json forecast.json graphs.json labels.json worlds.json",
    "emergence": "clock/clock-programs.json experiment.html",
    "compression": "experiment.html",
    "interpretation": "examples.json",
    "interaction": "milfoil-inquiry.json",
    "law": "milfoil-inquiry.json prior.json",
    "arrow": "direct.json",
    "time": "milfoil-inquiry.json prior.json",
    "contradiction": "key.json previous.json records.json",
    "continuation": "networks.json milfoil-inquiry.json",
}
