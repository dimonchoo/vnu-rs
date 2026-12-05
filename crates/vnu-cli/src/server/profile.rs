//! Resource profiles of the server: `VNU_PROFILE=eco|balanced|max` sets the
//! defaults of the worker count, the memo cache budget and the idle reset.
//! `VNU_SERVER_WORKERS`, `VNU_CACHE_MB` and `VNU_IDLE_RESET_SECS` still
//! override them one by one.

use std::time::Duration;

const MAX_WORKERS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// Least RAM and CPU at idle and under light load; slower under heavy load.
    Eco,
    /// The default: most of the speed at a small RSS.
    Balanced,
    /// Most throughput; RAM is no concern.
    Max,
}

impl Profile {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "eco" => Some(Self::Eco),
            "balanced" => Some(Self::Balanced),
            "max" => Some(Self::Max),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Eco => "eco",
            Self::Balanced => "balanced",
            Self::Max => "max",
        }
    }

    /// The most workers it starts by default: one per available CPU up to this.
    fn worker_cap(self) -> usize {
        match self {
            Self::Eco => 2,
            Self::Balanced => 8,
            Self::Max => MAX_WORKERS,
        }
    }

    /// The budget of all the workers' RELAX NG memo caches, in MB of RSS.
    fn cache_mb(self) -> usize {
        match self {
            Self::Eco => 12,
            Self::Balanced => 25,
            Self::Max => 250,
        }
    }

    /// Seconds a worker waits idle before it drops its caches; 0 keeps them.
    fn idle_reset_secs(self) -> u64 {
        match self {
            Self::Eco => 10,
            Self::Balanced => 30,
            Self::Max => 0,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ServerSettings {
    pub profile: Profile,
    pub workers: usize,
    pub cache_mb: usize,
    pub idle_reset: Option<Duration>,
}

impl ServerSettings {
    /// The settings from the environment, with `cpus` available.
    pub fn from_env(cpus: usize) -> Self {
        Self::resolve(|name| std::env::var(name).ok(), cpus)
    }

    fn resolve(env: impl Fn(&str) -> Option<String>, cpus: usize) -> Self {
        let profile = match env("VNU_PROFILE") {
            Some(value) => Profile::parse(&value).unwrap_or_else(|| {
                eprintln!("Ignoring VNU_PROFILE={:?}: not eco, balanced or max", value);
                Profile::Balanced
            }),
            None => Profile::Balanced,
        };
        let workers = number(&env, "VNU_SERVER_WORKERS")
            .unwrap_or_else(|| cpus.min(profile.worker_cap()))
            .clamp(1, MAX_WORKERS);
        let cache_mb = number(&env, "VNU_CACHE_MB").unwrap_or_else(|| profile.cache_mb());
        let idle_secs =
            number(&env, "VNU_IDLE_RESET_SECS").unwrap_or_else(|| profile.idle_reset_secs());
        Self {
            profile,
            workers,
            cache_mb,
            idle_reset: (idle_secs > 0).then(|| Duration::from_secs(idle_secs)),
        }
    }
}

/// A whole number from the environment; unset or not a number is `None`.
fn number<T: std::str::FromStr>(env: impl Fn(&str) -> Option<String>, name: &str) -> Option<T> {
    let value = env(name)?;
    let parsed = value.trim().parse().ok();
    if parsed.is_none() {
        eprintln!("Ignoring {}={:?}: not a whole number", name, value);
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve(vars: &[(&str, &str)], cpus: usize) -> ServerSettings {
        ServerSettings::resolve(
            |name| {
                vars.iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| v.to_string())
            },
            cpus,
        )
    }

    #[test]
    fn balanced_is_the_default() {
        let s = resolve(&[], 4);
        assert_eq!(s.profile, Profile::Balanced);
        assert_eq!((s.workers, s.cache_mb), (4, 25));
        assert_eq!(s.idle_reset, Some(Duration::from_secs(30)));
    }

    #[test]
    fn workers_follow_cpus_up_to_the_profile_cap() {
        assert_eq!(resolve(&[], 1).workers, 1);
        assert_eq!(resolve(&[], 12).workers, 8);
        assert_eq!(resolve(&[("VNU_PROFILE", "eco")], 1).workers, 1);
        assert_eq!(resolve(&[("VNU_PROFILE", "eco")], 8).workers, 2);
        assert_eq!(resolve(&[("VNU_PROFILE", "max")], 12).workers, 12);
        assert_eq!(resolve(&[("VNU_PROFILE", "max")], 64).workers, MAX_WORKERS);
    }

    #[test]
    fn profiles_set_cache_and_idle_reset() {
        let eco = resolve(&[("VNU_PROFILE", "eco")], 8);
        assert_eq!(eco.cache_mb, 12);
        assert_eq!(eco.idle_reset, Some(Duration::from_secs(10)));
        let max = resolve(&[("VNU_PROFILE", " MAX ")], 8);
        assert_eq!(max.profile, Profile::Max);
        assert_eq!(max.cache_mb, 250);
        assert_eq!(max.idle_reset, None);
    }

    #[test]
    fn explicit_variables_override_the_profile() {
        let s = resolve(
            &[
                ("VNU_PROFILE", "eco"),
                ("VNU_SERVER_WORKERS", "6"),
                ("VNU_CACHE_MB", "300"),
                ("VNU_IDLE_RESET_SECS", "0"),
            ],
            2,
        );
        assert_eq!((s.profile, s.workers, s.cache_mb), (Profile::Eco, 6, 300));
        assert_eq!(s.idle_reset, None);
        assert_eq!(resolve(&[("VNU_SERVER_WORKERS", "0")], 4).workers, 1);
        assert_eq!(
            resolve(&[("VNU_SERVER_WORKERS", "99")], 4).workers,
            MAX_WORKERS
        );
    }

    #[test]
    fn bad_values_fall_back_to_the_profile() {
        let s = resolve(&[("VNU_PROFILE", "turbo"), ("VNU_CACHE_MB", "lots")], 4);
        assert_eq!((s.profile, s.cache_mb), (Profile::Balanced, 25));
    }
}
