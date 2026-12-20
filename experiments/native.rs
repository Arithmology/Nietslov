//! Reproducible measurements of the engine, separate from the solver.
use crate::{finite, grid, linear, Int, Nat, Rational, Result};
use num_traits::One;
use serde_json::{json, Value};
use std::hint::black_box;
use std::time::Instant;

fn check_count(
    cases: &mut Vec<Value>,
    problem: String,
    expected: usize,
    limits: crate::goal::Resources,
) -> Result<()> {
    use crate::goal::{discover_with_resources, Answer};
    let r = discover_with_resources(&problem, limits);
    let mut c = r.certificate.ok_or("count missing")?;
    if c.problem != problem
        || !matches!(&c.answer,Answer::Count{count} if count==&expected.to_string())
        || !c.verify_with_resources(limits)?
    {
        return Err("incorrect count".into());
    }
    let short = crate::goal::Resources {
        work: r.work - 1,
        ..limits
    };
    if c.verify_with_resources(short).is_ok()
        || discover_with_resources(&problem, short)
            .certificate
            .is_some()
    {
        return Err("interrupted proof accepted".into());
    }
    cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work,"limits":limits}));
    c.answer = Answer::Count {
        count: (expected + 1).to_string(),
    };
    if c.verify_with_resources(limits)? {
        return Err("modified count accepted".into());
    }
    Ok(())
}

/// A domain with a single excluded address forces a chain of decisions.
/// Counts and membership have a direct arithmetic control at every depth.
pub fn depth() -> Result<Value> {
    let mut cases = Vec::new();
    for bits in [64usize, 512, 1024, 2048, 4096] {
        let outside = (Nat::one() << bits) - 1u32;
        let bound = &outside - 1u32;
        let g = grid::index(std::slice::from_ref(&bound), &json!(1), None, None, false)?
            .graph
            .ok_or("incomplete graph")?;
        if g.count() != &outside {
            return Err(format!("wrong cardinality at depth {bits}"));
        }
        for x in [Nat::default(), &bound >> 1, &bound - 1u32, bound] {
            let point = g.point(&x)?;
            if point != [x.clone()] || g.address(&point)? != Some(x) {
                return Err("address mismatch".into());
            }
        }
        if g.address(&[outside])?.is_some() {
            return Err("accepted excluded point".into());
        }
        cases.push(json!({"bits":bits,"nodes":g.nodes().len(),"count_exact":true,"round_trips":4,"excluded":1}));
    }
    Ok(json!({"cases":cases}))
}

fn sample<T>(repeats: u32, mut f: impl FnMut() -> Result<T>) -> Result<Value> {
    black_box(f()?);
    let mut samples = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..repeats {
            black_box(f()?);
        }
        samples.push((start.elapsed().as_nanos() / u128::from(repeats)) as u64);
    }
    let mut sorted = samples.clone();
    sorted.sort_unstable();
    Ok(json!({"repetitions":repeats,"median_ns":sorted[sorted.len()/2],"samples_ns":samples}))
}

/// Compare reconstructing the index for each question with preparing it once.
/// Timings are local diagnostics. Equality of answers is the pass criterion.
pub fn reuse() -> Result<Value> {
    let u = json!(["-", ["*", 3, "x0"], ["*", 2, "x1"]]);
    let expr = json!(["-", 25, ["*", u, u]]);
    let bounds = [Nat::from(127u8), Nat::from(127u8)];
    let build = || {
        grid::index(&bounds, &expr, None, None, false)?
            .graph
            .ok_or_else(|| "incomplete graph".to_string())
    };
    let g = build()?;
    let count = (0i32..128)
        .flat_map(|x| (0..128).map(move |y| (x, y)))
        .filter(|(x, y)| (3 * x - 2 * y).abs() <= 5)
        .count();
    if *g.count() != Nat::from(count) {
        return Err("count mismatch".into());
    }
    let addresses: Vec<_> = (0..32).map(|i| Nat::from(i * (count - 1) / 31)).collect();
    for address in &addresses {
        let point = g.point(address)?;
        if g.address(&point)?.as_ref() != Some(address) || build()?.point(address)? != point {
            return Err("reused and rebuilt answers differ".into());
        }
    }
    let rebuild = sample(1, || {
        for a in &addresses {
            black_box(build()?.point(a)?);
        }
        Ok(())
    })?;
    let prepared = sample(100, || {
        for a in &addresses {
            black_box(g.point(a)?);
        }
        Ok(())
    })?;
    let matrix: Vec<Vec<_>> = (0..24)
        .map(|i| {
            (0..12)
                .map(|j| Int::from((i * i + 3 * j + i * j * j) % 17))
                .collect()
        })
        .collect();
    let modulus = Int::from(2).pow(61) - 1;
    let fractions: Vec<Vec<_>> = matrix
        .iter()
        .map(|r| r.iter().cloned().map(Rational::from_integer).collect())
        .collect();
    let fit = linear::factor(&fractions, &[])?;
    let reduced = linear::factor_mod(&matrix, &[], &modulus)?;
    for (i, row) in matrix.iter().enumerate() {
        for (j, want) in row.iter().enumerate() {
            let value: Rational = fit
                .ports
                .iter()
                .zip(&fit.weights[i])
                .map(|(&k, c)| c * &fractions[k][j])
                .sum();
            let residue: Int = reduced
                .ports
                .iter()
                .zip(&reduced.weights[i])
                .map(|(&k, c)| c * &matrix[k][j])
                .sum();
            if value != fractions[i][j] || residue % &modulus != *want {
                return Err("factorization failed to reconstruct an input".into());
            }
        }
    }
    let rational = sample(5, || linear::factor(&fractions, &[]))?;
    let modular = sample(50, || linear::factor_mod(&matrix, &[], &modulus))?;
    let incidence: Vec<Vec<_>> = (0..10)
        .map(|k| (0..20).map(|j| Nat::from(u8::from(k == j / 2))).collect())
        .collect();
    let totals = vec![Nat::one(); incidence.len()];
    let choices = finite::supports(&incidence, &totals, None)?;
    if choices.len() != 1 << incidence.len()
        || choices
            .iter()
            .any(|s| s.len() != incidence.len() || s.iter().enumerate().any(|(i, j)| j / 2 != i))
    {
        return Err("independent choices mismatch".into());
    }
    // A contradiction in the last component cannot be repaired by any of
    // the 2^24 combinations allowed by the independent pairs before it.
    use crate::relation::{join, Key, Row};
    let mut laws = Vec::new();
    for i in 0..24 {
        let bit = Key::Hidden(format!("bit{i}"));
        let choices = vec![Row::from([(bit.clone(), q(0))]), Row::from([(bit, q(1))])];
        laws.extend([choices.clone(), choices]);
    }
    laws.push(vec![Row::from([(Key::Site(0), q(0))])]);
    laws.push(vec![Row::from([(Key::Site(0), q(1))])]);
    let completions = join(1, laws)?.len();
    if completions != 0 {
        return Err("accepted contradictory assignments".into());
    }
    let supports = sample(3, || finite::supports(&incidence, &totals, None))?;
    Ok(
        json!({"points":count,"queries":addresses.len(),"choices":choices.len(),"contradictory_completions":completions,
        "rebuilt":rebuild,"prepared":prepared,"rational":rational,"modular":modular,"supports":supports}),
    )
}

#[path = "affine_duality.rs"]
mod affine_duality;
#[path = "sweeps.rs"]
mod sweeps;
pub use affine_duality::study as affine_duality;
pub use sweeps::{sweep_closures, sweep_histories, sweep_joints, sweep_scale, sweep_wirings};

#[path = "absence.rs"]
mod absence;
#[path = "active_sphere.rs"]
mod active_sphere;
#[path = "affine_caps.rs"]
mod affine_caps;
#[path = "affine_witnesses.rs"]
mod affine_witnesses;
#[path = "aggregate_statements.rs"]
mod aggregate_statements;
#[path = "affine.rs"]
mod arithmetic;
#[path = "arithmetic_statements.rs"]
mod arithmetic_statements;
#[path = "assignment_tables.rs"]
mod assignment_tables;
#[path = "attained_optima.rs"]
mod attained_optima;
#[path = "auxiliary_questions.rs"]
mod auxiliary_questions;
#[path = "backward_questions.rs"]
mod backward_questions;
#[path = "balanced_draws.rs"]
mod balanced_draws;
#[path = "binary_selections.rs"]
mod binary_selections;
#[path = "binary_words.rs"]
mod binary_words;
#[path = "blindspots.rs"]
mod blindspots;
#[path = "certified_reductions.rs"]
mod certified_reductions;
#[path = "coefficient_bounds.rs"]
mod coefficient_bounds;
#[path = "coefficient_statements.rs"]
mod coefficient_statements;
#[path = "complete_projections.rs"]
mod complete_projections;
#[path = "complete_roots.rs"]
mod complete_roots;
#[path = "composable_search.rs"]
mod composable_search;
#[path = "composed_observations.rs"]
mod composed_observations;
#[path = "conditional_access.rs"]
mod conditional_access;
#[path = "conditional_choices.rs"]
mod conditional_choices;
#[path = "conditional_samples.rs"]
mod conditional_samples;
#[path = "conditioned_spaces.rs"]
mod conditioned_spaces;
#[path = "constructions.rs"]
mod constructions;
#[path = "convex_faces.rs"]
mod convex_faces;
#[path = "coordinate_statements.rs"]
mod coordinate_statements;
#[path = "cubic_moments.rs"]
mod cubic_moments;
#[path = "cyclic_positions.rs"]
mod cyclic_positions;
#[path = "cyclic_words.rs"]
mod cyclic_words;
#[path = "definition_closure.rs"]
mod definition_closure;
#[path = "determinant_bounds.rs"]
mod determinant_bounds;
#[path = "draw_reductions.rs"]
mod draw_reductions;
#[path = "edge_counts.rs"]
mod edge_counts;
#[path = "equivalence.rs"]
mod equivalence;
#[path = "exact_covers.rs"]
mod exact_covers;
#[path = "exact_observations.rs"]
mod exact_observations;
#[path = "exact_scalars.rs"]
mod exact_scalars;
#[path = "execution_plans.rs"]
mod execution_plans;
#[path = "exploration.rs"]
mod exploration;
#[path = "expression_closure.rs"]
mod expression_closure;
#[path = "factored_search.rs"]
mod factored_search;
#[path = "finite_expressions.rs"]
mod finite_expressions;
#[path = "finite_families.rs"]
mod finite_families;
#[path = "finite_frontiers.rs"]
mod finite_frontiers;
#[path = "finite_goals.rs"]
mod finite_goals;
#[path = "finite_moments.rs"]
mod finite_moments;
#[path = "finite_observations.rs"]
mod finite_observations;
#[path = "finite_orders.rs"]
mod finite_orders;
#[path = "finite_samples.rs"]
mod finite_samples;
#[path = "finite_transitions.rs"]
mod finite_transitions;
#[path = "function_statements.rs"]
mod function_statements;
#[path = "goal_discovery.rs"]
mod goal_discovery;
#[path = "gram_projections.rs"]
mod gram_projections;
#[path = "gram_volumes.rs"]
mod gram_volumes;
#[path = "hidden_relations.rs"]
mod hidden_relations;
#[path = "histories.rs"]
mod histories;
#[path = "identity_statements.rs"]
mod identity_statements;
#[path = "implications.rs"]
mod implications;
#[path = "implicit_quantities.rs"]
mod implicit_quantities;
#[path = "incidence_rows.rs"]
mod incidence_rows;
#[path = "indexed_statistics.rs"]
mod indexed_statistics;
#[path = "indexed_sums.rs"]
mod indexed_sums;
#[path = "induction.rs"]
mod induction;
#[path = "inferred_declarations.rs"]
mod inferred_declarations;
#[path = "integer_domains.rs"]
mod integer_domains;
#[path = "integer_rays.rs"]
mod integer_rays;
#[path = "integer_relations.rs"]
mod integer_relations;
#[path = "integer_simplices.rs"]
mod integer_simplices;
#[path = "integer_support.rs"]
mod integer_support;
#[path = "interactions.rs"]
mod interactions;
#[path = "inverse_images.rs"]
mod inverse_images;
#[path = "joints.rs"]
mod joints;
#[path = "labelled_samples.rs"]
mod labelled_samples;
#[path = "latin_rectangles.rs"]
mod latin_rectangles;
#[path = "linear_measurements.rs"]
mod linear_measurements;
#[path = "manifest_spacing.rs"]
mod manifest_spacing;
#[path = "matching_bounds.rs"]
mod matching_bounds;
#[path = "matrix_observations.rs"]
mod matrix_observations;
#[path = "matrix_relations.rs"]
mod matrix_relations;
#[path = "matrix_statements.rs"]
mod matrix_statements;
#[path = "measured_objects.rs"]
mod measured_objects;
#[path = "metric_data.rs"]
mod metric_data;
#[path = "model_moments.rs"]
mod model_moments;
#[path = "moment_quadrature.rs"]
mod moment_quadrature;
#[path = "named_samples.rs"]
mod named_samples;
#[path = "necessity.rs"]
mod necessity;
#[path = "neighbor_statistics.rs"]
mod neighbor_statistics;
#[path = "network_statements.rs"]
mod network_statements;
#[path = "observable_basis.rs"]
mod observable_basis;
#[path = "observable_images.rs"]
mod observable_images;
#[path = "observables.rs"]
mod observables;
#[path = "observation_bounds.rs"]
mod observation_bounds;
#[path = "observation_tables.rs"]
mod observation_tables;
#[path = "observations.rs"]
mod observations;
#[path = "orbit_intervals.rs"]
mod orbit_intervals;
#[path = "order_relations.rs"]
mod order_relations;
#[path = "ordered_lines.rs"]
mod ordered_lines;
#[path = "ordered_representations.rs"]
mod ordered_representations;
#[path = "partial_sums.rs"]
mod partial_sums;
#[path = "partition_proofs.rs"]
mod partition_proofs;
#[path = "periodic_observations.rs"]
mod periodic_observations;
#[path = "polynomial_calculus.rs"]
mod polynomial_calculus;
#[path = "polynomial_curves.rs"]
mod polynomial_curves;
#[path = "polynomial_lifts.rs"]
mod polynomial_lifts;
#[path = "polynomial_observations.rs"]
mod polynomial_observations;
#[path = "polynomial_operators.rs"]
mod polynomial_operators;
#[path = "polynomial_sums.rs"]
mod polynomial_sums;
#[path = "power_windows.rs"]
mod power_windows;
#[path = "problem_manifests.rs"]
mod problem_manifests;
#[path = "product_bounds.rs"]
mod product_bounds;
#[path = "quadratic_contacts.rs"]
mod quadratic_contacts;
#[path = "quadratic_sections.rs"]
mod quadratic_sections;
#[path = "quadratic_witnesses.rs"]
mod quadratic_witnesses;
#[path = "quarter.rs"]
mod quarter;
#[path = "question_roles.rs"]
mod question_roles;
#[path = "questions.rs"]
mod questions;
#[path = "rank_approximation.rs"]
mod rank_approximation;
#[path = "ratio_sums.rs"]
mod ratio_sums;
#[path = "reductions.rs"]
mod reductions;
#[path = "relational_models.rs"]
mod relational_models;
#[path = "renewal.rs"]
mod renewal;
#[path = "resource_budgets.rs"]
mod resource_budgets;
#[path = "sharp_bounds.rs"]
mod sharp_bounds;
#[path = "simplex_bounds.rs"]
mod simplex_bounds;
#[path = "spectrum.rs"]
mod spectrum;
#[path = "spherical_distances.rs"]
mod spherical_distances;
#[path = "spherical_energy.rs"]
mod spherical_energy;
#[path = "state_values.rs"]
mod state_values;
#[path = "statement_recovery.rs"]
mod statement_recovery;
#[path = "sum_streams.rs"]
mod sum_streams;
#[path = "tangent_arithmetic.rs"]
mod tangent_arithmetic;
#[path = "target_reductions.rs"]
mod target_reductions;
#[path = "transfer.rs"]
mod transfer;
#[path = "vector_statements.rs"]
mod vector_statements;
#[path = "vieta_descent.rs"]
mod vieta_descent;
pub use absence::absence;
pub use active_sphere::study as active_sphere;
pub use affine_caps::study as affine_caps;
pub use affine_witnesses::study as affine_witnesses;
pub use aggregate_statements::study as aggregate_statements;
pub use arithmetic::arithmetic;
pub use arithmetic_statements::study as arithmetic_statements;
pub use assignment_tables::study as assignment_tables;
pub use attained_optima::study as attained_optima;
pub use auxiliary_questions::study as auxiliary_questions;
pub use backward_questions::study as backward_questions;
pub use balanced_draws::study as balanced_draws;
pub use binary_selections::study as binary_selections;
pub use binary_words::study as binary_words;
pub use blindspots::blindspots;
pub use certified_reductions::study as certified_reductions;
pub use coefficient_bounds::study as coefficient_bounds;
pub use coefficient_statements::study as coefficient_statements;
pub use complete_projections::study as complete_projections;
pub use complete_roots::study as complete_roots;
pub use composable_search::study as composable_search;
pub use composed_observations::study as composed_observations;
pub use conditional_access::study as conditional_access;
pub use conditional_choices::study as conditional_choices;
pub use conditional_samples::study as conditional_samples;
pub use conditioned_spaces::study as conditioned_spaces;
pub use constructions::study as constructions;
pub use convex_faces::study as convex_faces;
pub use coordinate_statements::study as coordinate_statements;
pub use cubic_moments::study as cubic_moments;
pub use cyclic_positions::study as cyclic_positions;
pub use cyclic_words::study as cyclic_words;
pub use definition_closure::study as definition_closure;
pub use determinant_bounds::study as determinant_bounds;
pub use draw_reductions::study as draw_reductions;
pub use edge_counts::study as edge_counts;
pub use equivalence::study as equivalence;
pub use exact_covers::study as exact_covers;
pub use exact_observations::study as exact_observations;
pub use exact_scalars::study as exact_scalars;
pub use execution_plans::study as execution_plans;
pub use exploration::exploration;
pub use expression_closure::study as expression_closure;
pub use factored_search::study as factored_search;
pub use finite_expressions::study as finite_expressions;
pub use finite_families::study as finite_families;
pub use finite_frontiers::study as finite_frontiers;
pub use finite_goals::study as finite_goals;
pub use finite_moments::study as finite_moments;
pub use finite_observations::study as finite_observations;
pub use finite_orders::study as finite_orders;
pub use finite_samples::study as finite_samples;
pub use finite_transitions::study as finite_transitions;
pub use function_statements::study as function_statements;
pub use goal_discovery::study as goal_discovery;
pub use gram_projections::study as gram_projections;
pub use gram_volumes::study as gram_volumes;
pub use hidden_relations::study as hidden_relations;
pub use histories::histories;
pub use identity_statements::study as identity_statements;
pub use implications::implications;
pub use implicit_quantities::study as implicit_quantities;
pub use incidence_rows::study as incidence_rows;
pub use indexed_statistics::study as indexed_statistics;
pub use indexed_sums::study as indexed_sums;
pub use induction::induction;
pub use inferred_declarations::study as inferred_declarations;
pub use integer_domains::study as integer_domains;
pub use integer_rays::study as integer_rays;
pub use integer_relations::study as integer_relations;
pub use integer_simplices::study as integer_simplices;
pub use integer_support::study as integer_support;
pub use interactions::interactions;
pub use inverse_images::study as inverse_images;
pub use joints::joints;
pub use labelled_samples::study as labelled_samples;
pub use latin_rectangles::study as latin_rectangles;
pub use linear_measurements::study as linear_measurements;
pub use manifest_spacing::study as manifest_spacing;
pub use matching_bounds::study as matching_bounds;
pub use matrix_observations::study as matrix_observations;
pub use matrix_relations::study as matrix_relations;
pub use matrix_statements::study as matrix_statements;
pub use measured_objects::study as measured_objects;
pub use metric_data::study as metric_data;
pub use model_moments::study as model_moments;
pub use moment_quadrature::study as moment_quadrature;
pub use named_samples::study as named_samples;
pub use necessity::study as necessity;
pub use neighbor_statistics::study as neighbor_statistics;
pub use network_statements::study as network_statements;
pub use observable_basis::study as observable_basis;
pub use observable_images::study as observable_images;
pub use observables::study as observables;
pub use observation_bounds::study as observation_bounds;
pub use observation_tables::study as observation_tables;
pub use observations::observations;
pub use orbit_intervals::study as orbit_intervals;
pub use order_relations::study as order_relations;
pub use ordered_lines::study as ordered_lines;
pub use ordered_representations::study as ordered_representations;
pub use partial_sums::study as partial_sums;
pub use partition_proofs::study as partition_proofs;
pub use periodic_observations::study as periodic_observations;
pub use polynomial_calculus::study as polynomial_calculus;
pub use polynomial_curves::study as polynomial_curves;
pub use polynomial_lifts::study as polynomial_lifts;
pub use polynomial_observations::study as polynomial_observations;
pub use polynomial_operators::study as polynomial_operators;
pub use polynomial_sums::study as polynomial_sums;
pub use power_windows::study as power_windows;
pub use problem_manifests::study as problem_manifests;
pub use product_bounds::study as product_bounds;
pub use quadratic_contacts::study as quadratic_contacts;
pub use quadratic_sections::study as quadratic_sections;
pub use quadratic_witnesses::study as quadratic_witnesses;
pub use quarter::quarter;
pub use question_roles::study as question_roles;
pub use questions::study as questions;
pub use rank_approximation::study as rank_approximation;
pub use ratio_sums::study as ratio_sums;
pub use reductions::study as reductions;
pub use relational_models::study as relational_models;
pub use renewal::renewal;
pub use resource_budgets::study as resource_budgets;
pub use sharp_bounds::study as sharp_bounds;
pub use simplex_bounds::study as simplex_bounds;
pub use spectrum::study as spectrum;
pub use spherical_distances::study as spherical_distances;
pub use spherical_energy::study as spherical_energy;
pub use state_values::study as state_values;
pub use statement_recovery::study as statement_recovery;
pub use sum_streams::study as sum_streams;
pub use tangent_arithmetic::study as tangent_arithmetic;
pub use target_reductions::study as target_reductions;
pub use transfer::transfer;
pub use vector_statements::study as vector_statements;
pub use vieta_descent::study as vieta_descent;

fn q(i: i32) -> Rational {
    Rational::from_integer(i.into())
}
fn reconstruct(decoder: &crate::relation::Decoder, values: &[Rational]) -> Result<Vec<Rational>> {
    decoder.read(
        &decoder
            .ports()
            .iter()
            .map(|&i| values[i].clone())
            .collect::<Vec<_>>(),
    )
}
