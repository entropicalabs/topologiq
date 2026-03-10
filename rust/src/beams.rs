use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;

use pyo3::PyErr;
use pyo3::types::PyAnyMethods;
use pyo3::{FromPyObject, PyResult, pyfunction};
use pyo3_stub_gen::derive::gen_stub_pyclass;
use pyo3_stub_gen::derive::gen_stub_pyfunction;

type StandardCoord = (i64, i64, i64);

#[gen_stub_pyclass]
#[derive(Debug, Clone)]
pub struct BeamAxisComponent {
    direction: i8,
    range: RangeInclusive<i64>,
}

// Manual extraction from Python object with attributes `start`, `end`, and `direction` to create a `BeamAxisComponent`.
impl<'a, 'py> FromPyObject<'a, 'py> for BeamAxisComponent {
    type Error = PyErr;

    fn extract(obj: pyo3::Borrowed<'a, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        let start = obj.getattr("start")?.extract::<f64>()? as i64;
        let end = obj.getattr("end")?.extract::<f64>()? as i64;
        let direction = obj.getattr("direction")?.extract::<i64>()? as i8;

        Ok(Self {
            direction,
            range: if direction >= 0 {
                start..=end
            } else {
                end..=start
            },
        })
    }
}

impl BeamAxisComponent {
    fn start(&self) -> &i64 {
        self.range.start()
    }

    fn contains(&self, point: &i64) -> bool {
        self.range.contains(point)
    }

    // Similar to the original `to_array` Python method
    fn materialise(&self, len_of_materialised_beam: i64) -> Option<impl Iterator<Item = i64>> {
        if self.direction == 0 {
            return None;
        }
        Some((0..len_of_materialised_beam).map(move |i| i * self.direction as i64 + self.start()))
    }
}

type CubeBeams = Vec<SingleBeam>;

#[gen_stub_pyclass]
#[derive(Debug, Clone, FromPyObject)]
pub struct SingleBeam {
    pub x: BeamAxisComponent,
    pub y: BeamAxisComponent,
    pub z: BeamAxisComponent,
}

impl SingleBeam {
    fn contains(&self, coords: &StandardCoord) -> bool {
        let (x, y, z) = coords;
        self.x.contains(x) && self.y.contains(y) && self.z.contains(z)
    }

    fn intersects(&self, other: &SingleBeam, len_of_materialised_beam: i64) -> bool {
        if let Some(beam) = self.x.materialise(len_of_materialised_beam) {
            return beam
                .map(|i| (i, *self.y.start(), *self.z.start()))
                .any(|coord| other.contains(&coord));
        }

        if let Some(beam) = self.y.materialise(len_of_materialised_beam) {
            return beam
                .map(|i| (*self.x.start(), i, *self.z.start()))
                .any(|coord| other.contains(&coord));
        }

        if let Some(beam) = self.z.materialise(len_of_materialised_beam) {
            return beam
                .map(|i| (*self.x.start(), *self.y.start(), i))
                .any(|coord| other.contains(&coord));
        }

        false
    }
}

/// Check that move does not break any beams of cubes that need all their exits.
///
#[gen_stub_pyfunction]
#[pyfunction]
pub fn check_critical_beams(
    critical_beams: HashMap<i64, (StandardCoord, i64, CubeBeams, CubeBeams)>,
    full_path_coords: HashSet<StandardCoord>,
    nxt_coords: StandardCoord,
    tgt_coords: StandardCoord,
    src_tgt_ids: (i64, i64),
) -> PyResult<bool> {
    for (out_id, (_, out_min_exit_num, _, out_beams_short)) in critical_beams.iter() {
        let mut out_clashes = 0;

        // Look for clashes against path
        for out_beam in out_beams_short.iter() {
            if full_path_coords
                .iter()
                .any(|coord| out_beam.contains(coord))
            {
                out_clashes += 1;
            }
        }

        // Determine if clashes are within tolerance
        let is_src_or_tgt = src_tgt_ids.0 == *out_id || src_tgt_ids.1 == *out_id;
        let src_tgt_adjust = if is_src_or_tgt { 1 } else { 0 };
        let out_pending = if !is_src_or_tgt { 1 } else { *out_min_exit_num };

        if out_beams_short.len() as i64 + src_tgt_adjust - out_clashes < out_pending.min(1) {
            return Ok(false);
        }

        // Look for clashes against the beams of other cubes
        if out_clashes > 0 && nxt_coords == tgt_coords && !is_src_or_tgt {
            for (in_id, (_, in_min_exit_num, _, in_beams_short)) in critical_beams.iter() {
                let mut in_clashes = 0;
                for in_beam in in_beams_short.iter() {
                    if out_beams_short
                        .iter()
                        .any(|out_beam| out_beam.intersects(in_beam, 9))
                    {
                        in_clashes += 1;
                    }
                }

                let is_src_or_tgt = src_tgt_ids.0 == *in_id || src_tgt_ids.1 == *in_id;
                let src_tgt_adjust = if is_src_or_tgt { 1 } else { 0 };
                let in_pending = if !is_src_or_tgt { 1 } else { *in_min_exit_num };

                if in_beams_short.len() as i64 + src_tgt_adjust - in_clashes < in_pending.min(1) {
                    return Ok(false);
                }
            }
        }
    }

    Ok(true)
}
