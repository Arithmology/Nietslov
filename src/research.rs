//! The experiment catalog is separate from the mathematics.
use crate::{experiments, Result};
use serde::Serialize;
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Serialize)]
pub struct Experiment {
    pub name: &'static str,
    pub title: &'static str,
    pub requires: &'static [&'static str],
    #[serde(skip)]
    native: Option<fn() -> Result<Value>>,
}

const LEAN: &[&str] = &["Lean 4.37.1"];

pub const CATALOG: &[Experiment] = &[
    Experiment {
        name: "formal-families",
        title: "Do scoped expressions and subset domains preserve exact counts?",
        requires: &[],
        native: Some(experiments::formal_families),
    },
    Experiment {
        name: "witness-width",
        title: "Can low-degree images certify wider rational witnesses?",
        requires: &[],
        native: Some(experiments::witness_width),
    },
    Experiment {
        name: "guarded-images",
        title: "Can exact sign tests precede a many-to-one observation?",
        requires: &[],
        native: Some(experiments::guarded_images),
    },
    Experiment {
        name: "cofinite-images",
        title: "Which values are missing from an infinite coordinate image?",
        requires: &[],
        native: Some(experiments::cofinite_images),
    },
    Experiment {
        name: "empty-optimizers",
        title: "Can a finite witness search prove that no optimizer exists?",
        requires: &[],
        native: Some(experiments::empty_optimizers),
    },
    Experiment {
        name: "image-coefficients",
        title: "Can exact images reuse a repeated rational coefficient?",
        requires: &[],
        native: Some(experiments::image_coefficients),
    },
    Experiment {
        name: "evidence-status",
        title: "Does a command fail when the evidence it checks does?",
        requires: &[],
        native: Some(experiments::evidence_status),
    },
    Experiment {
        name: "impossible-manifests",
        title: "Can the same integer declarations be checked by two independent engines?",
        requires: &[],
        native: Some(experiments::impossible_manifests),
    },
    Experiment {
        name: "solution-sets",
        title: "Do complete sets agree with enumeration and integer divisibility?",
        requires: &[],
        native: Some(experiments::solution_sets),
    },
    Experiment {
        name: "equivalence",
        title: "Do equivalent requests preserve operands, domains and answers?",
        requires: LEAN,
        native: Some(experiments::equivalence),
    },
    Experiment {
        name: "observations",
        title: "Can successive rational readings replace one algebraic snapshot?",
        requires: &[],
        native: Some(experiments::observations),
    },
    Experiment {
        name: "constructions",
        title: "Can a question alone yield a verified infinite family?",
        requires: LEAN,
        native: Some(experiments::constructions),
    },
    Experiment {
        name: "measured-objects",
        title: "Can the same constraints recover a requested quantity in a different unit?",
        requires: LEAN,
        native: Some(experiments::measured_objects),
    },
    Experiment {
        name: "expression-closure",
        title: "Can one expression retain its meaning across models, objects and finite spaces?",
        requires: LEAN,
        native: Some(experiments::expression_closure),
    },
    Experiment {
        name: "conditioned-spaces",
        title: "Can equal remaining observations share one calculation without losing probability mass?",
        requires: LEAN,
        native: Some(experiments::conditioned_spaces),
    },
    Experiment {
        name: "definition-closure",
        title: "Can one definition recover every observable direction?",
        requires: LEAN,
        native: Some(experiments::definition_closure),
    },
    Experiment {
        name: "relational-models",
        title: "Can the same relationships recover different observations?",
        requires: LEAN,
        native: Some(experiments::relational_models),
    },
    Experiment {
        name: "inverse-images",
        title: "Can a change of coordinates preserve every admissible solution?",
        requires: LEAN,
        native: Some(experiments::inverse_images),
    },
    Experiment {
        name: "hidden-relations",
        title: "Can the premises determine an observation before it enters elimination?",
        requires: LEAN,
        native: Some(experiments::hidden_relations),
    },
    Experiment {
        name: "sharp-bounds",
        title: "Can a global inequality and an attaining point be discovered together?",
        requires: LEAN,
        native: Some(experiments::sharp_bounds),
    },
    Experiment {
        name: "attained-optima",
        title: "Can the solver prove a bound and construct a point attaining it?",
        requires: LEAN,
        native: Some(experiments::attained_optima),
    },
    Experiment {
        name: "certified-reductions",
        title: "Which reductions preserve the observation and its domain?",
        requires: LEAN,
        native: Some(experiments::certified_reductions),
    },
    Experiment {
        name: "exact-observations",
        title: "Can an exact observation survive a change of representation?",
        requires: LEAN,
        native: Some(experiments::exact_observations),
    },
    Experiment {
        name: "finite-expressions",
        title: "Can a finite distribution retain the operands of an exact expression?",
        requires: LEAN,
        native: Some(experiments::finite_expressions),
    },
    Experiment {
        name: "quadratic-witnesses",
        title: "Can irrational inputs attain a rational observation?",
        requires: LEAN,
        native: Some(experiments::quadratic_witnesses),
    },
    Experiment {
        name: "product-bounds",
        title: "Can a product determine a finite integer domain?",
        requires: LEAN,
        native: Some(experiments::product_bounds),
    },
    Experiment {
        name: "periodic-observations",
        title: "How much of a periodic domain must be examined?",
        requires: LEAN,
        native: Some(experiments::periodic_observations),
    },
    Experiment {
        name: "observation-bounds",
        title: "Which bounds on the observation can be attained?",
        requires: LEAN,
        native: Some(experiments::observation_bounds),
    },
    Experiment {
        name: "affine-witnesses",
        title: "Can a forced observation be attained inside the allowed region?",
        requires: LEAN,
        native: Some(experiments::affine_witnesses),
    },
    Experiment {
        name: "composed-observations",
        title: "Which intermediate observations suffice for the requested answer?",
        requires: LEAN,
        native: Some(experiments::composed_observations),
    },
    Experiment {
        name: "observable-images",
        title: "Can the possible answers be finite when the state is not?",
        requires: LEAN,
        native: Some(experiments::observable_images),
    },
    Experiment {
        name: "balanced-draws",
        title: "Can a draw without replacement be counted through equal-sum partitions?",
        requires: LEAN,
        native: Some(experiments::balanced_draws),
    },
    Experiment {
        name: "draw-reductions",
        title: "Can a reduction be certified before its residual count is known?",
        requires: LEAN,
        native: Some(experiments::draw_reductions),
    },
    Experiment {
        name: "partition-proofs",
        title: "Can the kernel count balanced draws by disjoint partitions and labelings?",
        requires: LEAN,
        native: Some(experiments::partition_proofs),
    },
    Experiment {
        name: "factored-search",
        title: "Can shared expressions and local constraints recover an exact minimum or count?",
        requires: &[],
        native: Some(experiments::factored_search),
    },
    Experiment {
        name: "spherical-designs",
        title: "Can a sharp pair bound and an exact Gram matrix agree with Jensen?",
        requires: &[],
        native: Some(experiments::spherical_designs),
    },
    Experiment {
        name: "cycle-seams",
        title: "Can paired endpoints certify closed spanning chains?",
        requires: &[],
        native: Some(experiments::cycle_seams),
    },
    Experiment {
        name: "rank-gaps",
        title: "Can ordered gaps preserve forbidden subsequence counts?",
        requires: &[],
        native: Some(experiments::rank_gaps),
    },
    Experiment {
        name: "edge-partitions",
        title: "Can isomorphic residual graphs share counts without losing labels?",
        requires: &[],
        native: Some(experiments::edge_partitions),
    },
    Experiment {
        name: "ideal-layers",
        title: "Can a cut at an interior slice count the same ideals as point growth?",
        requires: &[],
        native: Some(experiments::ideal_layers),
    },
    Experiment {
        name: "margin-volumes",
        title: "Can lattice counts recover the volume of bounded simplex sections?",
        requires: &[],
        native: Some(experiments::margin_volumes),
    },
    Experiment {
        name: "block-arrays",
        title: "Can overlapping block constraints be recovered after relabeling?",
        requires: &[],
        native: Some(experiments::block_arrays),
    },
    Experiment {
        name: "line-covers",
        title: "Can the boundary of unused lines certify a minimum cover?",
        requires: &[],
        native: Some(experiments::line_covers),
    },
    Experiment {
        name: "selection-bounds",
        title: "Can interval restrictions and cyclic orbits certify maximum selections?",
        requires: &[],
        native: Some(experiments::selection_bounds),
    },
    Experiment {
        name: "order-intersections",
        title: "Can interval restrictions be joined without losing a valid order?",
        requires: &[],
        native: Some(experiments::order_intersections),
    },
    Experiment {
        name: "map-orbits",
        title: "Can a cyclic quotient remove the root without losing edge reversals?",
        requires: &[],
        native: Some(experiments::map_orbits),
    },
    Experiment {
        name: "character-counts",
        title: "Can a shape restriction count two simultaneous subsequence bounds?",
        requires: &[],
        native: Some(experiments::character_counts),
    },
    Experiment {
        name: "cut-states",
        title: "Does counting across a moving cut preserve every proper coloring?",
        requires: &[],
        native: Some(experiments::cut_states),
    },
    Experiment {
        name: "joint-integrals",
        title: "Can a joint measure preserve exact normalization and contact events?",
        requires: &[],
        native: Some(experiments::joint_integrals),
    },
    Experiment {
        name: "cycle-index",
        title: "Can a finite action replace enumeration without losing stabilizers?",
        requires: &[],
        native: Some(experiments::cycle_index),
    },
    Experiment {
        name: "orbit-intervals",
        title: "Can a change of orbit order turn a finite count into interval lengths?",
        requires: &[],
        native: Some(experiments::orbit_intervals),
    },
    Experiment {
        name: "power-windows",
        title: "Can modular constraints keep a minimum search within a small table?",
        requires: &[],
        native: Some(experiments::power_windows),
    },
    Experiment {
        name: "resource-budgets",
        title: "Can explicit work, storage and worker limits preserve exact answers?",
        requires: &[],
        native: Some(experiments::resource_budgets),
    },
    Experiment {
        name: "composable-search",
        title: "Can exact reductions, one-sided bounds and attainment survive independent replay?",
        requires: &[],
        native: Some(experiments::composable_search),
    },
    Experiment {
        name: "ordered-representations",
        title: "Can ordering the values or the coordinates prove an exact extremum?",
        requires: &[],
        native: Some(experiments::ordered_representations),
    },
    Experiment {
        name: "partial-sums",
        title: "Can overlapping sum constraints share exact counts of continuations?",
        requires: LEAN,
        native: Some(experiments::partial_sums),
    },
    Experiment {
        name: "convex-faces",
        title: "Can a tangent on a face prove a global quadratic bound?",
        requires: LEAN,
        native: Some(experiments::convex_faces),
    },
    Experiment {
        name: "tangent-arithmetic",
        title: "Can Lean check dense rational tangent identities under the same proof limits?",
        requires: LEAN,
        native: Some(experiments::tangent_arithmetic),
    },
    Experiment {
        name: "quadratic-sections",
        title: "Can a bound on a linear subspace certify the original quadratic extremum?",
        requires: &[],
        native: Some(experiments::quadratic_sections),
    },
    Experiment {
        name: "quadratic-contacts",
        title: "Can touching constraints certify a sharp enclosing radius?",
        requires: LEAN,
        native: Some(experiments::quadratic_contacts),
    },
    Experiment {
        name: "simplex-bounds",
        title: "Can a weighted square identity certify an edge optimum over the whole simplex?",
        requires: LEAN,
        native: Some(experiments::simplex_bounds),
    },
    Experiment {
        name: "exact-covers",
        title: "Which requirements remain after a selection?",
        requires: &[],
        native: Some(experiments::exact_covers),
    },
    Experiment {
        name: "finite-orders",
        title: "Can incidences and costs reveal the objects being ordered?",
        requires: &[],
        native: Some(experiments::finite_orders),
    },
    Experiment {
        name: "sum-streams",
        title: "Can ordered streams count equal sums without storing every pair?",
        requires: &[],
        native: Some(experiments::sum_streams),
    },
    Experiment {
        name: "integer-relations",
        title: "Which integer relations determine a count or extremum?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/integer-relations.jsonl"))),
    },
    Experiment {
        name: "indexed-statistics",
        title: "Which observations follow from the whole sequence?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/indexed-statistics.jsonl"))),
    },
    Experiment {
        name: "observation-tables",
        title: "Can polynomial observations retain their pairing through compilation?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/observation-tables.jsonl"))),
    },
    Experiment {
        name: "metric-data",
        title: "What do metric data determine about a figure?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/metric-data.jsonl"))),
    },
    Experiment {
        name: "finite-moments",
        title: "What can moments and partial independence determine?",
        requires: &[],
        native: Some(experiments::finite_moments),
    },
    Experiment {
        name: "linear-measurements",
        title: "What can coordinate measurements and fixed endpoints determine?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/linear-measurements.jsonl"))),
    },
    Experiment {
        name: "polynomial-observations",
        title: "What can integrals and coefficient observations determine?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/polynomial-observations.jsonl"))),
    },
    Experiment {
        name: "matrix-relations",
        title: "What do matrix relations and rank conditions determine?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/matrix-relations.jsonl"))),
    },
    Experiment {
        name: "polynomial-curves",
        title: "Which local curve observations and orbit conditions suffice?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/polynomial-curves.jsonl"))),
    },
    Experiment {
        name: "indexed-sums",
        title: "Which indexed sums admit certified extrema?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/indexed-sums.jsonl"))),
    },
    Experiment {
        name: "conditional-samples",
        title: "Which finite observations determine a conditional statistic?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/conditional-samples.jsonl"))),
    },
    Experiment {
        name: "cyclic-positions",
        title: "Which position constraints determine a path or cycle statistic?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/cyclic-positions.jsonl"))),
    },
    Experiment {
        name: "lean-exports",
        title: "Which certificates can Lean check?",
        requires: &[],
        native: Some(experiments::lean_exports),
    },
    Experiment {
        name: "elementary-questions",
        title: "Can the engine settle ordinary questions about one unknown, whole numbers and long sums?",
        requires: &[],
        native: Some(experiments::elementary_questions),
    },
    Experiment {
        name: "elementary-lean",
        title: "Can Lean check the answers to ordinary questions?",
        requires: LEAN,
        native: Some(experiments::elementary_lean),
    },
    Experiment {
        name: "table-proofs",
        title: "Can Lean check a count or an optimum that comes from a table?",
        requires: LEAN,
        native: Some(experiments::table_proofs),
    },
    Experiment {
        name: "manifest-spacing",
        title: "Do YAML line breaks preserve mathematical inputs?",
        requires: &[],
        native: Some(experiments::manifest_spacing),
    },
    Experiment {
        name: "state-values",
        title: "What do mixtures and absorbing states determine?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/state-values.jsonl"))),
    },
    Experiment {
        name: "execution-plans",
        title: "Can independent calculations and replay keep their smallest useful plans?",
        requires: &[],
        native: Some(experiments::execution_plans),
    },
    Experiment {
        name: "integer-simplices",
        title: "Which integer edge tuples realize a tetrahedron?",
        requires: &[],
        native: Some(experiments::integer_simplices),
    },
    Experiment {
        name: "model-moments",
        title: "Can complete power sums bypass a common denominator?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/model-moments.jsonl"))),
    },
    Experiment {
        name: "coefficient-statements",
        title: "Which coefficients follow from the equations at zero?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/coefficient-statements.jsonl"))),
    },
    Experiment {
        name: "network-statements",
        title: "Can weighted networks share one indexed representation?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/network-statements.jsonl"))),
    },
    Experiment {
        name: "arithmetic-statements",
        title: "Can integer questions preserve endpoints, alternatives and multiplicity?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/arithmetic-statements.jsonl"))),
    },
    Experiment {
        name: "coordinate-statements",
        title: "Can coordinate observations preserve every possible value?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/coordinate-statements.jsonl"))),
    },
    Experiment {
        name: "aggregate-statements",
        title: "Can a group of unnamed entries or coordinates determine an observation?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/aggregate-statements.jsonl"))),
    },
    Experiment {
        name: "identity-statements",
        title: "Can a polynomial identity determine an observation without a degree hint?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/identity-statements.jsonl"))),
    },
    Experiment {
        name: "matrix-statements",
        title: "Can matrix observations retain their algebra without supplied coordinates?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/matrix-statements.jsonl"))),
    },
    Experiment {
        name: "vector-statements",
        title: "Can geometric questions recover their own coordinates?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/vector-statements.jsonl"))),
    },
    Experiment {
        name: "function-statements",
        title: "Can functions and sequences be read in their own notation?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/function-statements.jsonl"))),
    },
    Experiment {
        name: "declared-scalars",
        title: "Which exact values follow from scalar declarations?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/declared-scalars.jsonl"))),
    },
    Experiment {
        name: "problem-manifests",
        title: "Can indexed declarations recover finite counts without supplied coordinates?",
        requires: &[],
        native: Some(experiments::problem_manifests),
    },
    Experiment {
        name: "integer-domains",
        title: "Can mandatory comparisons prove a finite integer domain?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/integer-domains.jsonl"))),
    },
    Experiment {
        name: "labelled-samples",
        title: "Do conditional observations preserve repeated labels?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/labelled-samples.jsonl"))),
    },
    Experiment {
        name: "ordered-lines",
        title: "Can ordered lines express and count finite arrays?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/ordered-lines.jsonl"))),
    },
    Experiment {
        name: "assignment-tables",
        title: "Can assignment and flow questions share a decision table?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/assignment-tables.jsonl"))),
    },
    Experiment {
        name: "incidence-rows",
        title: "Which labeled choices satisfy the same incidence constraints?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/incidence-rows.jsonl"))),
    },
    Experiment {
        name: "finite-transitions",
        title: "Can binary tables express relations, compositions and synchronous updates?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/finite-transitions.jsonl"))),
    },
    Experiment {
        name: "finite-families",
        title: "Which finite structures can be counted through incidence and composition?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/finite-families.jsonl"))),
    },
    Experiment {
        name: "neighbor-statistics",
        title: "Which assignments obey the local constraints on a labeled graph?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/neighbor-statistics.jsonl"))),
    },
    Experiment {
        name: "named-samples",
        title: "Can one sampling law govern both the condition and the observation?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/named-samples.jsonl"))),
    },
    Experiment {
        name: "binary-words",
        title: "Do the endpoints of a finite sample touch?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/binary-words.jsonl"))),
    },
    Experiment {
        name: "finite-samples",
        title: "Can a declaration preserve sampling order, replacement and conditional events?",
        requires: &[],
        native: Some(|| experiments::declarations::compare(include_str!("../experiments/declarations/finite-samples.jsonl"))),
    },
    Experiment {
        name: "finite-frontiers",
        title: "Which partial assignments leave the same finite question?",
        requires: &[],
        native: Some(experiments::finite_frontiers),
    },
    Experiment {
        name: "integer-rays",
        title: "Can adjacent fractions bound an unbounded search for integer optima?",
        requires: &[],
        native: Some(experiments::integer_rays),
    },
    Experiment {
        name: "vieta-descent",
        title: "Can descending one coordinate count a finite integer variety?",
        requires: &[],
        native: Some(experiments::vieta_descent),
    },
    Experiment {
        name: "polynomial-lifts",
        title: "Does each projected root lift through the entire polynomial?",
        requires: &[],
        native: Some(experiments::polynomial_lifts),
    },
    Experiment {
        name: "integer-support",
        title: "Which positive coordinates can contribute to the optimum?",
        requires: &[],
        native: Some(experiments::integer_support),
    },
    Experiment {
        name: "edge-counts",
        title: "Can edge incidence certify counts without listing assignments?",
        requires: &[],
        native: Some(experiments::edge_counts),
    },
    Experiment {
        name: "binary-selections",
        title: "How large can a selection be under competing capacity and coverage requirements?",
        requires: &[],
        native: Some(experiments::binary_selections),
    },
    Experiment {
        name: "affine-caps",
        title: "Can forbidden triples reveal independent affine geometries?",
        requires: &[],
        native: Some(experiments::affine_caps),
    },
    Experiment {
        name: "conditional-choices",
        title: "Can implications count functions under composition constraints?",
        requires: &[],
        native: Some(experiments::conditional_choices),
    },
    Experiment {
        name: "cyclic-words",
        title: "Can distance constraints recover a cycle through all binary words?",
        requires: &[],
        native: Some(experiments::cyclic_words),
    },
    Experiment {
        name: "latin-rectangles",
        title: "Can inequalities reveal complete rows and columns?",
        requires: &[],
        native: Some(experiments::latin_rectangles),
    },
    Experiment {
        name: "order-relations",
        title: "Can transitivity recover a labeled order?",
        requires: &[],
        native: Some(experiments::order_relations),
    },
    Experiment {
        name: "active-sphere",
        title: "Which weighted points fit on a sphere?",
        requires: &[],
        native: Some(experiments::active_sphere),
    },
    Experiment {
        name: "complete-projections",
        title: "Can a bound on the number of positive solutions certify a complete projection?",
        requires: &[],
        native: Some(experiments::complete_projections),
    },
    Experiment {
        name: "ratio-sums",
        title: "Can positive ratios reveal a sharp bound after scaling and permutation?",
        requires: &[],
        native: Some(experiments::ratio_sums),
    },
    Experiment {
        name: "cubic-moments",
        title: "Can symmetry reduce cubic extrema to multiplicities?",
        requires: &[],
        native: Some(experiments::cubic_moments),
    },
    Experiment {
        name: "moment-quadrature",
        title: "Can a finite distribution attain the next moment bound?",
        requires: &[],
        native: Some(experiments::moment_quadrature),
    },
    Experiment {
        name: "rank-approximation",
        title: "Can a projection certify a least-squares matrix fit?",
        requires: &[],
        native: Some(experiments::rank_approximation),
    },
    Experiment {
        name: "coefficient-bounds",
        title: "Can a convolution prove a sharp coefficient bound?",
        requires: &[],
        native: Some(experiments::coefficient_bounds),
    },
    Experiment {
        name: "gram-projections",
        title: "Can one rank identity certify three different geometric bounds?",
        requires: &[],
        native: Some(experiments::gram_projections),
    },
    Experiment {
        name: "gram-volumes",
        title: "Can a Gram matrix certify the largest attainable volume?",
        requires: &[],
        native: Some(experiments::gram_volumes),
    },
    Experiment {
        name: "determinant-bounds",
        title: "Can row inner products certify a determinant optimum?",
        requires: &[],
        native: Some(experiments::determinant_bounds),
    },
    Experiment {
        name: "affine-duality",
        title: "Can linear constraints prove sharp moment bounds and fixed values?",
        requires: &[],
        native: Some(experiments::affine_duality),
    },
    Experiment {
        name: "spherical-energy",
        title: "Can a Gram matrix prove an inverse-power energy minimum on a sphere?",
        requires: &[],
        native: Some(experiments::spherical_energy),
    },
    Experiment {
        name: "spherical-distances",
        title: "Can a Gram matrix certify an optimal separation without prescribing coordinates?",
        requires: &[],
        native: Some(experiments::spherical_distances),
    },
    Experiment {
        name: "backward-questions",
        title: "Can the prover work backwards from a target to useful observations and bounds?",
        requires: LEAN,
        native: Some(experiments::backward_questions),
    },
    Experiment {
        name: "target-reductions",
        title: "Can proven intermediate observations determine an open target?",
        requires: LEAN,
        native: Some(experiments::target_reductions),
    },
    Experiment {
        name: "conditional-access",
        title: "Which linear observations stay fixed when a coordinate is supplied?",
        requires: &[],
        native: Some(experiments::conditional_access),
    },
    Experiment {
        name: "observable-basis",
        title: "Which observations are fixed before a target is named?",
        requires: LEAN,
        native: Some(experiments::observable_basis),
    },
    Experiment {
        name: "matching-bounds",
        title: "Can two attained extrema determine an unresolved observation?",
        requires: LEAN,
        native: Some(experiments::matching_bounds),
    },
    Experiment {
        name: "matrix-observations",
        title: "Which matrix observations share a representation?",
        requires: LEAN,
        native: Some(experiments::matrix_observations),
    },
    Experiment {
        name: "polynomial-calculus",
        title: "Can one polynomial representation prove slopes and integrals?",
        requires: LEAN,
        native: Some(experiments::polynomial_calculus),
    },
    Experiment {
        name: "exact-scalars",
        title: "Can closed operations feed every representation?",
        requires: LEAN,
        native: Some(experiments::exact_scalars),
    },
    Experiment {
        name: "finite-observations",
        title: "Which observations of a list survive an unknown translation?",
        requires: LEAN,
        native: Some(experiments::finite_observations),
    },
    Experiment {
        name: "polynomial-operators",
        title: "Can the equation reveal the space of possible solutions?",
        requires: LEAN,
        native: Some(experiments::polynomial_operators),
    },
    Experiment {
        name: "polynomial-sums",
        title: "Can a solver discover one exact sum for every endpoint?",
        requires: LEAN,
        native: Some(experiments::polynomial_sums),
    },
    Experiment {
        name: "observables",
        title: "Can a polynomial observation be constant on an infinite solution set?",
        requires: LEAN,
        native: Some(experiments::observables),
    },
    Experiment {
        name: "complete-roots",
        title: "Can a finite index certify a complete answer on an unbounded field?",
        requires: LEAN,
        native: Some(experiments::complete_roots),
    },
    Experiment {
        name: "finite-goals",
        title: "Can integer constraints determine a reading when the hidden state varies?",
        requires: LEAN,
        native: Some(experiments::finite_goals),
    },
    Experiment {
        name: "goal-discovery",
        title: "When does a different representation settle the original question?",
        requires: LEAN,
        native: Some(experiments::goal_discovery),
    },
    Experiment {
        name: "auxiliary-questions",
        title: "Can a stronger question make a blocked construction possible?",
        requires: LEAN,
        native: Some(experiments::auxiliary_questions),
    },
    Experiment {
        name: "reductions",
        title: "Can meetings learned from small starts reduce larger Collatz orbits?",
        requires: LEAN,
        native: Some(experiments::reductions),
    },
    Experiment {
        name: "spectrum",
        title: "Can unnamed actions reveal a domain, local values and a zero test?",
        requires: &[],
        native: Some(experiments::spectrum),
    },
    Experiment {
        name: "questions",
        title: "Which polynomial questions answer other questions?",
        requires: LEAN,
        native: Some(experiments::questions),
    },
    Experiment {
        name: "quarter",
        title: "Can Lean independently prove that 1/4 is approached but never reached?",
        requires: LEAN,
        native: Some(experiments::quarter),
    },
    Experiment {
        name: "implications",
        title: "When does the span of closed observations admit an impossible reading?",
        requires: &[],
        native: Some(experiments::implications),
    },
    Experiment {
        name: "exploration",
        title: "Can probes reveal necessary consequences without supplied laws?",
        requires: &[],
        native: Some(experiments::exploration),
    },
    Experiment {
        name: "sweep-closures",
        title: "Does counting answers save probes over all four-site closures?",
        requires: &[],
        native: Some(experiments::sweep_closures),
    },
    Experiment {
        name: "sweep-wirings",
        title: "Do gains transfer to every four-site successor function?",
        requires: &[],
        native: Some(experiments::sweep_wirings),
    },
    Experiment {
        name: "sweep-joints",
        title: "What if single sites never reveal a consequence?",
        requires: &[],
        native: Some(experiments::sweep_joints),
    },
    Experiment {
        name: "sweep-histories",
        title: "Can one word identify several independent machines faster?",
        requires: &[],
        native: Some(experiments::sweep_histories),
    },
    Experiment {
        name: "sweep-scale",
        title: "Do early gains survive a complete fourteen-site learning run?",
        requires: &[],
        native: Some(experiments::sweep_scale),
    },
    Experiment {
        name: "histories",
        title: "Which parts of an interaction history can be retained as a set?",
        requires: &[],
        native: Some(experiments::histories),
    },
    Experiment {
        name: "arithmetic",
        title: "Can unbounded arithmetic reveal its own finite state space?",
        requires: &[],
        native: Some(experiments::arithmetic),
    },
    Experiment {
        name: "absence",
        title: "When can an event that has never occurred be excluded forever?",
        requires: &[],
        native: Some(experiments::absence),
    },
    Experiment {
        name: "induction",
        title: "Which states and interactions can jointly explain an unlabelled record?",
        requires: &[],
        native: Some(experiments::induction),
    },
    Experiment {
        name: "interactions",
        title: "Can repeated trials reveal both predictive states and interaction effects?",
        requires: &[],
        native: Some(experiments::interactions),
    },
    Experiment {
        name: "renewal",
        title: "Can a continuous history supply its own repeatable trials?",
        requires: &[],
        native: Some(experiments::renewal),
    },
    Experiment {
        name: "transfer",
        title: "Which experiments and consequences can two systems share?",
        requires: &[],
        native: Some(experiments::transfer),
    },
    Experiment {
        name: "blindspots",
        title: "Which different actions does the engine itself identify?",
        requires: &[],
        native: Some(experiments::blindspots),
    },
    Experiment {
        name: "necessity",
        title: "Which differences does a changing record have to keep?",
        requires: &[],
        native: Some(experiments::necessity),
    },
    Experiment {
        name: "joints",
        title: "Can identical streams require different joint observations?",
        requires: &[],
        native: Some(experiments::joints),
    },
    Experiment {
        name: "numerical-representations",
        title: "A number you can use in reverse",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "discovery",
        title: "Let the relation determine what to remember",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "rule-discovery",
        title: "When the machine chooses its next experiment",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "substrate",
        title: "How little does a numerical machine need to be told?",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "recognition",
        title: "When the machine can replace part of itself",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "emergence",
        title: "When the loop supplies its own requirement",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "compression",
        title: "One order can build a machine and prove its behavior",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "interpretation",
        title: "How a machine can discover a space of interpretations",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "interaction",
        title: "How an observation can prepare its own experiment",
        requires: &["research", "c++17"],
        native: None,
    },
    Experiment {
        name: "readiness",
        title: "The record is in the change",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "law",
        title: "Where a response comes from",
        requires: &["research", "c++17"],
        native: None,
    },
    Experiment {
        name: "arrow",
        title: "An interaction that implies a larger copy of itself",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "time",
        title: "The empty house",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "contradiction",
        title: "What a contradiction forces",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "continuation",
        title: "What continues when a decoder fails?",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "depth",
        title: "How deep a decision graph can we address exactly?",
        requires: &[],
        native: Some(experiments::depth),
    },
    Experiment {
        name: "reuse",
        title: "What changes when independent work is factored and a graph is reused?",
        requires: &[],
        native: Some(experiments::reuse),
    },
];

fn interpreter() -> PathBuf {
    if let Some(path) = env::var_os("NIETSLOV_PYTHON") {
        return PathBuf::from(path);
    }
    env::current_exe()
        .ok()
        .map(|exe| {
            exe.with_file_name(if cfg!(windows) {
                "python.exe"
            } else {
                "python"
            })
        })
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("python3"))
}

// Only the historical protocols need the optional research environment.
fn archived(name: &str, output: Option<&Path>) -> Result<Value> {
    let mut command = Command::new(interpreter());
    // Older runners accept only name and output. Requiring both build
    // arguments also prevents a legacy installation from running unchecked.
    command.args([
        "-I",
        "-m",
        "_nietslov_archive.experiments.runner",
        env!("CARGO_PKG_VERSION"),
        env!("NIETSLOV_REVISION"),
        name,
    ]);
    if let Some(dir) = output {
        command.arg(dir);
    }
    let reply = command
        .output()
        .map_err(|e| format!("install nietslov[research] to reproduce {name} ({e})"))?;
    if !reply.status.success() {
        let detail = String::from_utf8_lossy(&reply.stderr);
        if detail.contains("No module named '_nietslov_archive") {
            return Err(format!("install nietslov[research] to reproduce {name}"));
        }
        if detail.contains("TypeError: run_experiment()") {
            return Err(
                "incompatible research runner, install the matching nietslov[research] revision"
                    .into(),
            );
        }
        return Err(detail.trim().into());
    }
    serde_json::from_slice(&reply.stdout).map_err(|e| format!("invalid {name} report ({e})"))
}

/// A study has to say which of its answers have no Lean export. An export
/// that fails unannounced is an error.
fn export(dir: &Path, suffix: &str, certificate: &Value, native_only: bool) -> Result<()> {
    if !native_only {
        let source = crate::execute(
            &serde_json::json!({"operation":"lean_source","certificate":certificate}),
        )?;
        fs::write(
            dir.join(format!("Proof{suffix}.lean")),
            source.as_str().ok_or("expected Lean source")?,
        )
        .map_err(|e| e.to_string())?;
    }
    fs::write(
        dir.join(format!("certificate{suffix}.json")),
        format!("{certificate}\n"),
    )
    .map_err(|e| e.to_string())
}

fn proofs(dir: &Path, result: &Value) -> Result<()> {
    fs::write(dir.join("lean-toolchain"), crate::lean::TOOLCHAIN).map_err(|e| e.to_string())?;
    if let Some(cert) = result.get("certificate") {
        return export(dir, "", cert, false);
    }
    let cases = result["cases"].as_array().ok_or("missing proof cases")?;
    for (i, case) in cases.iter().enumerate() {
        if let Some(cert) = case.get("certificate").filter(|c| !c.is_null()) {
            export(dir, &i.to_string(), cert, case["native_only"] == true)?;
        } else if let Some(reduction) = case.get("reduction") {
            let source = reduction["source"]
                .as_str()
                .ok_or("missing reduction proof")?;
            fs::write(dir.join(format!("Reduction{i}.lean")), source).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Run from the bundled inputs. Never replace an existing evidence directory.
pub fn run(name: &str, output: Option<&Path>) -> Result<Value> {
    let study = CATALOG
        .iter()
        .find(|e| e.name == name)
        .ok_or_else(|| format!("unknown experiment {name}"))?;
    if output.is_some_and(Path::exists) {
        return Err("output directory already exists".into());
    }
    let result = if let Some(run) = study.native {
        let result = run()?;
        if let Some(dir) = output {
            if let Some(parent) = dir.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::create_dir(dir).map_err(|e| e.to_string())?;
            if study.requires == LEAN {
                proofs(dir, &result)?;
            }
            let text = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
            fs::write(dir.join("result.json"), text + "\n").map_err(|e| e.to_string())?;
        }
        result
    } else {
        archived(name, output)?
    };
    if let Some(dir) = output {
        fs::write(
            dir.join("revision.txt"),
            concat!(env!("NIETSLOV_REVISION"), "\n"),
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(result)
}
