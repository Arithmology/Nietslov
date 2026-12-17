//! Can successive rational readings replace one algebraic snapshot?
use super::{q, reconstruct};
use crate::{relation::Decoder, Rational as Q, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Network {
    id: usize,
    edges: Vec<[usize; 2]>,
    ports: Vec<usize>,
    decoder: Vec<Vec<String>>,
}
#[derive(Deserialize)]
struct Control {
    d: usize,
    miss: BTreeSet<usize>,
}
#[derive(Deserialize)]
struct Controls {
    degrees: Vec<Control>,
}

// The rational, unit-drive specialization of continuation's six-site dynamics.
fn step(network: &Network, state: &[Q]) -> Vec<Q> {
    let mut sums = vec![q(0); state.len()];
    for &[a, b] in &network.edges {
        sums[a] += &state[b];
        sums[b] += &state[a];
    }
    state
        .iter()
        .zip(sums)
        .map(|(x, s)| (q(7) * x + q(1) - x * s) / q(8))
        .collect()
}
fn matches(d: &Decoder, network: &Network) -> Result<bool> {
    if d.ports().len() != network.ports.len() {
        return Ok(false);
    }
    for i in 0..network.ports.len() {
        let column: Vec<Q> = network
            .decoder
            .iter()
            .map(|row| row[i].parse())
            .collect::<std::result::Result<_, _>>()
            .map_err(|_| "invalid reference decoder")?;
        if reconstruct(d, &column)? != column {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn observations() -> Result<Value> {
    let networks: Vec<Network> =
        serde_json::from_str(include_str!("../continuation/networks.json"))
            .map_err(|e| e.to_string())?;
    let controls: Controls = serde_json::from_str(include_str!("../continuation/controls.json"))
        .map_err(|e| e.to_string())?;
    let mut single = BTreeSet::new();
    let mut misses = vec![BTreeSet::new(); 6];
    let mut seventh = 0;
    for network in &networks {
        let mut d = Decoder::new(6, vec![])?;
        let mut state = vec![q(0); 6];
        for (i, missed) in misses.iter_mut().enumerate() {
            state = step(network, &state);
            d.observe(&state)?;
            // Each step receives only the previous ports and weights.
            d = Decoder::resume(d.ports().to_vec(), d.weights().to_vec(), vec![])?;
            if !matches(&d, network)? {
                missed.insert(network.id);
            }
            if i == 3 {
                let mut control = Decoder::new(6, vec![])?;
                control.observe(&state)?;
                if !matches(&control, network)? {
                    single.insert(network.id);
                }
            }
        }
        let unseen = step(network, &state);
        if reconstruct(&d, &unseen)? != unseen {
            return Err(format!("seventh reading failed on {}", network.id));
        }
        seventh += 1;
    }
    for (i, missed) in misses.iter().enumerate() {
        let control = controls
            .degrees
            .iter()
            .find(|c| c.d == i + 1)
            .ok_or("missing degree control")?;
        if control.miss != *missed || (i == 0 && single != control.miss) {
            return Err(format!("degree {} control mismatch", i + 1));
        }
    }
    let total = networks.len();
    let successive: Vec<_> = misses.iter().map(|m| total - m.len()).collect();
    Ok(
        json!({"networks":total,"single_snapshot":total-single.len(),"successive":successive,"seventh_reconstructed":seventh}),
    )
}
