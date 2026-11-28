// SPDX-License-Identifier: GPL-3.0-only
//! What a LOD run is expected to write and take, from lodwright's plan: the terrain blocks the Profile's settings give
//! the worlds, counted by [`lodwright_contract::Estimate`]. The figures cover terrain only (lodwright's plan does not
//! know object or tree LOD), so the answer says what it covers and a reader must not take it for the size of the
//! whole output.
//!
//! Planning reads every plugin of the Load order and rasterises each world, so it takes seconds to a minute on a large
//! list: a window asks for it after the plan, in the background, and shows nothing until it arrives.

use lodwright_contract::{BlockCost, Estimate, Request};
use lodwright_core::terrain::{LevelSettings, TerrainSettings, plan_world};
use nvmod_instance::NvmodInstance;
use serde::{Deserialize, Serialize};

/// What a run is expected to write and take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LodEstimate {
    /// Bytes of the terrain files the run writes.
    pub output_bytes: u64,
    /// Seconds the run is expected to take with `threads` workers.
    pub expected_seconds: u64,
    /// The worker threads the duration assumes.
    pub threads: u32,
    /// The worlds the figures are for.
    pub worlds: Vec<String>,
    /// What the figures cover: `terrain` for now.
    pub covers: Vec<String>,
}

impl LodEstimate {
    fn of(estimate: &Estimate, worlds: Vec<String>) -> LodEstimate {
        LodEstimate {
            output_bytes: estimate.output_bytes,
            expected_seconds: estimate.expected_seconds,
            threads: estimate.threads,
            worlds,
            covers: estimate.covers.clone(),
        }
    }

    /// The expected time in whole minutes, rounded up, at least 1.
    #[must_use]
    pub fn minutes(&self) -> u64 {
        self.expected_seconds.div_ceil(60).max(1)
    }
}

/// The terrain settings a request asks for, as lodwright reads them.
fn terrain_settings(request: &Request) -> TerrainSettings {
    if request.terrain.levels.is_empty() {
        return TerrainSettings::default();
    }
    TerrainSettings {
        levels: request
            .terrain
            .levels
            .iter()
            .map(|l| LevelSettings {
                level: l.level,
                quality: l.quality,
                max_vertices: l.max_vertices as usize,
                diffuse_size: l.diffuse_size,
                normal_size: l.normal_size,
                specular_alpha: l.specular_alpha,
                skirts: l.skirts,
            })
            .collect(),
    }
}

/// The workers a run uses: the request's own count, else every core of the machine.
fn threads_of(request: &Request) -> u32 {
    request.limits.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map_or(1, |n| u32::try_from(n.get()).unwrap_or(u32::MAX))
    })
}

/// The estimate of a run of `profile` of `instance`.
///
/// # Errors
/// The plan is refused, terrain LOD is switched off (the figures cover terrain only), the plugins cannot be read, or a
/// world cannot be planned; each in words.
pub fn estimate(instance: &NvmodInstance, profile: &str) -> Result<LodEstimate, String> {
    let plan = super::plan(instance, profile, &[], false)?;
    let request: Request = serde_json::from_value(plan.request.clone())
        .map_err(|e| format!("the request could not be read: {e}"))?;
    if !request.terrain.enabled {
        return Err("terrain LOD is switched off: there is nothing to estimate".to_owned());
    }
    let settings = terrain_settings(&request);
    let threads = threads_of(&request);
    let worlds = lodwright_api::load::load_worlds(&plan.data_folder, &plan.plugins)
        .map_err(|e| e.summary)?;
    let chosen: Vec<_> = worlds
        .iter()
        .filter(|w| {
            request.worlds.is_empty()
                || request
                    .worlds
                    .iter()
                    .any(|n| n.eq_ignore_ascii_case(w.name()))
        })
        .collect();
    let mut parts = Vec::new();
    let mut names = Vec::new();
    for world in chosen {
        let terrain =
            plan_world(world, &settings).map_err(|e| format!("world {}: {e}", world.name()))?;
        parts.push(Estimate::of_blocks(&costs(&terrain), threads));
        names.push(world.name().to_owned());
    }
    Ok(LodEstimate::of(&Estimate::combine(&parts, threads), names))
}

/// What each block of a terrain plan costs.
fn costs(plan: &lodwright_core::terrain::TerrainPlan) -> Vec<BlockCost> {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    plan.blocks
        .iter()
        .map(|b| BlockCost {
            vertices: count(b.vertices),
            triangles: count(b.triangles),
            diffuse_size: b.diffuse_size,
            normal_size: b.normal_size,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lodwright_contract::{LevelRequest, TerrainRequest};

    #[test]
    fn the_levels_of_a_request_become_the_terrain_settings_and_none_means_the_defaults() {
        let mut request = Request::new("/d", &["A.esm"], "/o");
        assert_eq!(
            terrain_settings(&request).levels.len(),
            TerrainSettings::default().levels.len()
        );
        request.terrain = TerrainRequest {
            levels: vec![LevelRequest {
                level: 8,
                quality: 1.5,
                max_vertices: 900,
                diffuse_size: 512,
                normal_size: 256,
                specular_alpha: true,
                skirts: false,
            }],
            ..request.terrain
        };
        let s = terrain_settings(&request);
        assert_eq!(s.levels.len(), 1);
        let l = &s.levels[0];
        assert_eq!(
            (l.level, l.max_vertices, l.diffuse_size, l.normal_size),
            (8, 900, 512, 256)
        );
        assert!(l.specular_alpha && !l.skirts);
    }

    #[test]
    fn the_threads_are_the_requests_or_the_machines() {
        let mut request = Request::new("/d", &["A.esm"], "/o");
        assert!(threads_of(&request) >= 1);
        request.limits.threads = Some(3);
        assert_eq!(threads_of(&request), 3);
    }

    #[test]
    fn the_minutes_round_up_and_are_at_least_one() {
        let at = |seconds| LodEstimate {
            output_bytes: 0,
            expected_seconds: seconds,
            threads: 1,
            worlds: Vec::new(),
            covers: vec!["terrain".to_owned()],
        };
        assert_eq!(
            (at(0).minutes(), at(60).minutes(), at(61).minutes()),
            (1, 1, 2)
        );
    }

    #[test]
    fn an_estimate_carries_the_sum_of_its_worlds_and_what_it_covers() {
        let block = BlockCost {
            vertices: 1000,
            triangles: 1800,
            diffuse_size: 256,
            normal_size: 128,
        };
        let a = Estimate::of_blocks(&[block; 10], 4);
        let both = Estimate::combine(&[a.clone(), a.clone()], 4);
        let e = LodEstimate::of(&both, vec!["A".into(), "B".into()]);
        assert_eq!(e.output_bytes, 2 * a.output_bytes);
        assert_eq!((e.threads, e.worlds.len()), (4, 2));
        assert_eq!(e.covers, ["terrain"]);
    }

    #[test]
    fn a_profile_without_plugins_is_refused_with_the_plans_words() {
        let dir = nvmod_testkit::TempDir::new("lod-estimate");
        let instance = NvmodInstance::open_read_only(dir.path());
        assert!(instance.is_err() || estimate(&instance.unwrap(), "default").is_err());
    }
}
