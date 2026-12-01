// SPDX-License-Identifier: GPL-3.0-only
//! The Staging tree of a profile, built when a command needs it and it is not there yet.
//!
//! A profile made by `profile create` has no Staging tree. The setup pipeline builds one in its Stage step, but a
//! wizard that makes the profile itself never runs that step, and the commands that read the tree (the Load order
//! sort, the LOD commands) refused with "has no Staging tree". [`ensure_staged`] builds it the way `stage` does, and
//! does nothing when the tree is there.

use std::path::Path;

use nvmod_api::job::{CancelToken, NoProgress, Outcome};
use nvmod_api::stage::StageRequest;
use nvmod_instance::NvmodInstance;

/// Whether the profile `profile` of the Instance at `instance` has a Staging tree (`None` names the selected
/// profile). False for a folder that is not an Instance and for a profile that does not resolve.
#[must_use]
pub fn is_staged(instance: &Path, profile: Option<&str>) -> bool {
    let Ok(opened) = NvmodInstance::open_read_only(instance) else {
        return false;
    };
    opened
        .resolve_profile(profile)
        .is_ok_and(|name| opened.staging_dir(&name).join("data").is_dir())
}

/// Builds the Staging tree of `profile` when it is missing, as `stage` does, and does nothing when it is there.
///
/// A folder that is not an Instance, and a profile that does not resolve, are left alone: the command that asked
/// reports those in its own words. The caller holds the Instance lock when it writes.
///
/// # Errors
/// The reason the staging was refused or failed, in plain words.
pub fn ensure_staged(instance: &Path, profile: Option<&str>) -> Result<(), String> {
    let Ok(opened) = NvmodInstance::open_read_only(instance) else {
        return Ok(());
    };
    let Ok(name) = opened.resolve_profile(profile) else {
        return Ok(());
    };
    if opened.staging_dir(&name).join("data").is_dir() {
        return Ok(());
    }
    let request = StageRequest {
        instance: instance.to_path_buf(),
        profile: Some(name),
        copy: false,
        full: false,
    };
    match nvmod_api::stage::stage(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(_)) => Ok(()),
        Ok(Outcome::Cancelled) => Err("cancelled".to_owned()),
        Err(e) => Err(e.summary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{BaseBuilder, PluginBuilder, TempDir, write_file};

    fn instance() -> (TempDir, TempDir, std::path::PathBuf) {
        let base = TempDir::new("staging-core-base");
        BaseBuilder::steam().write(base.path());
        write_file(
            base.path(),
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let dir = TempDir::new("staging-core-inst");
        let root = dir.path().join("i");
        let init = nvmod_api::init::CreateRequest {
            instance: root.clone(),
            base: base.path().to_owned(),
        };
        nvmod_api::init::create(&init, &mut NoProgress, &CancelToken::new()).unwrap();
        let profile = nvmod_api::profile::CreateRequest {
            instance: root.clone(),
            name: Some("Made".to_owned()),
        };
        nvmod_api::profile::create(&profile, &mut NoProgress, &CancelToken::new()).unwrap();
        (base, dir, root)
    }

    #[test]
    fn a_profile_without_a_staging_tree_gets_one_and_then_keeps_it() {
        let (_base, _dir, root) = instance();
        assert!(!is_staged(&root, Some("Made")));
        ensure_staged(&root, Some("Made")).unwrap();
        assert!(is_staged(&root, Some("Made")));
        ensure_staged(&root, Some("Made")).unwrap();
        assert!(is_staged(&root, Some("Made")));
    }

    #[test]
    fn a_folder_that_is_not_an_instance_is_left_to_the_command_that_asked() {
        let dir = TempDir::new("staging-core-none");
        assert!(!is_staged(dir.path(), None));
        assert_eq!(ensure_staged(dir.path(), None), Ok(()));
    }
}
