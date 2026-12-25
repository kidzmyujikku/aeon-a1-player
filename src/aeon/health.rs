//! Thermal, battery, and power-efficiency service (Linux sysfs + deterministic mock).

use std::time::{Duration, Instant};

/// Software thermal states with hysteresis (see docs/handoff/THERMAL_MANAGEMENT.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThermalTier {
    #[default]
    Normal,
    Warm,
    Hot,
    Critical,
}

impl ThermalTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Warm => "WARM",
            Self::Hot => "HOT",
            Self::Critical => "CRITICAL",
        }
    }
}

/// Snapshot of system health telemetry. All readings are optional so desktop/QEMU
/// environments without sensors degrade cleanly.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealthSnapshot {
    pub soc_temp_c: Option<f32>,
    pub batt_temp_c: Option<f32>,
    pub batt_percent: Option<u8>,
    pub charging: bool,
    /// True when the hardware charger IC / JEITA circuit inhibits charging (e.g. too hot/cold).
    pub charge_inhibited: bool,
}

/// Read-only software policy flags derived from `ThermalTier` and user toggles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolicyFlags {
    pub tier: ThermalTier,
    pub allow_manga_prefetch: bool,
    pub allow_bg_downloads: bool,
    pub allow_heavy_modal: bool,
    pub brightness_cap_pct: u8,
    pub must_shutdown: bool,
}

impl Default for PolicyFlags {
    fn default() -> Self {
        Self {
            tier: ThermalTier::Normal,
            allow_manga_prefetch: true,
            allow_bg_downloads: true,
            allow_heavy_modal: true,
            brightness_cap_pct: 100,
            must_shutdown: false,
        }
    }
}

/// Hardware telemetry abstraction (never bypasses kernel/hardware safety protections).
pub trait SystemHealthProvider: Send {
    fn poll(&mut self) -> HealthSnapshot;
}

/// Linux `sysfs` telemetry reader (`/sys/class/thermal`, `/sys/class/power_supply`).
#[derive(Default)]
pub struct SysfsHealthProvider;

impl SystemHealthProvider for SysfsHealthProvider {
    fn poll(&mut self) -> HealthSnapshot {
        #[cfg(target_os = "linux")]
        {
            read_linux_sysfs()
        }
        #[cfg(not(target_os = "linux"))]
        {
            HealthSnapshot::default()
        }
    }
}

#[cfg(target_os = "linux")]
fn read_linux_sysfs() -> HealthSnapshot {
    use std::fs;
    let mut snap = HealthSnapshot::default();

    // Pick highest valid thermal_zone millidegree Celsius reading as conservative SoC proxy.
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        let mut max_c: Option<f32> = None;
        for entry in entries.flatten() {
            let name = entry.file_name();
            if !name.to_string_lossy().starts_with("thermal_zone") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(entry.path().join("temp"))
                && let Ok(milli) = raw.trim().parse::<i64>()
                && (0..=150_000).contains(&milli)
            {
                let c = milli as f32 / 1000.0;
                max_c = Some(max_c.map_or(c, |prev| prev.max(c)));
            }
        }
        snap.soc_temp_c = max_c;
    }

    // Inspect first battery power_supply entry.
    if let Ok(entries) = fs::read_dir("/sys/class/power_supply") {
        for entry in entries.flatten() {
            let p = entry.path();
            let kind = fs::read_to_string(p.join("type")).unwrap_or_default();
            if kind.trim() != "Battery" {
                continue;
            }
            if let Ok(cap) = fs::read_to_string(p.join("capacity"))
                && let Ok(pct) = cap.trim().parse::<u8>()
            {
                snap.batt_percent = Some(pct.min(100));
            }
            let status = fs::read_to_string(p.join("status")).unwrap_or_default();
            let health = fs::read_to_string(p.join("health")).unwrap_or_default();
            snap.charging = status.trim().eq_ignore_ascii_case("Charging");
            snap.charge_inhibited = status.trim().eq_ignore_ascii_case("Not charging")
                && matches!(health.trim(), "Overheat" | "Cold" | "Warm" | "Cool");
            if let Ok(raw) = fs::read_to_string(p.join("temp"))
                && let Ok(tenths) = raw.trim().parse::<i64>()
                && (-200..=1000).contains(&tenths)
            {
                snap.batt_temp_c = Some(tenths as f32 / 10.0);
            }
            break;
        }
    }

    snap
}

/// Deterministic mock health provider for QEMU, desktop simulation, and unit tests.
pub struct MockHealthProvider {
    pub snapshot: HealthSnapshot,
}

impl MockHealthProvider {
    pub fn from_env_value(value: &str) -> Self {
        let snapshot = match value.trim().to_ascii_lowercase().as_str() {
            "warm" => HealthSnapshot { soc_temp_c: Some(67.0), batt_temp_c: Some(39.0), batt_percent: Some(74), charging: false, charge_inhibited: false },
            "hot" => HealthSnapshot { soc_temp_c: Some(77.0), batt_temp_c: Some(42.5), batt_percent: Some(68), charging: false, charge_inhibited: true },
            "critical" => HealthSnapshot { soc_temp_c: Some(86.0), batt_temp_c: Some(46.0), batt_percent: Some(62), charging: false, charge_inhibited: true },
            "low_battery" => HealthSnapshot { soc_temp_c: Some(46.0), batt_temp_c: Some(33.0), batt_percent: Some(12), charging: false, charge_inhibited: false },
            "charge_paused" => HealthSnapshot { soc_temp_c: Some(58.0), batt_temp_c: Some(41.0), batt_percent: Some(54), charging: false, charge_inhibited: true },
            _ => HealthSnapshot { soc_temp_c: Some(48.0), batt_temp_c: Some(33.0), batt_percent: Some(78), charging: false, charge_inhibited: false },
        };
        Self { snapshot }
    }
}

impl SystemHealthProvider for MockHealthProvider {
    fn poll(&mut self) -> HealthSnapshot {
        self.snapshot
    }
}

/// Hysteresis state machine computing workload-shedding policy from telemetry.
pub struct ThermalPolicyEngine {
    provider: Box<dyn SystemHealthProvider>,
    last_poll: Option<Instant>,
    pub snapshot: HealthSnapshot,
    tier: ThermalTier,
    cool_since: Option<Instant>,
    pub battery_saver: bool,
    pub offline_mode: bool,
}

impl ThermalPolicyEngine {
    pub fn new(provider: Box<dyn SystemHealthProvider>) -> Self {
        let mut engine = Self {
            provider,
            last_poll: None,
            snapshot: HealthSnapshot::default(),
            tier: ThermalTier::Normal,
            cool_since: None,
            battery_saver: false,
            offline_mode: false,
        };
        engine.poll_now(Instant::now());
        engine
    }

    pub fn from_env() -> Self {
        let provider: Box<dyn SystemHealthProvider> = match std::env::var("AEON_MOCK_HEALTH") {
            Ok(val) if !val.trim().is_empty() => Box::new(MockHealthProvider::from_env_value(&val)),
            _ => Box::new(SysfsHealthProvider),
        };
        Self::new(provider)
    }

    /// Poll telemetry at most once per `interval` (e.g. 5s active, 30s screen-off).
    pub fn maybe_poll(&mut self, now: Instant, interval: Duration) {
        if self.last_poll.is_none_or(|t| now.duration_since(t) >= interval) {
            self.poll_now(now);
        }
    }

    pub fn poll_now(&mut self, now: Instant) {
        self.snapshot = self.provider.poll();
        self.last_poll = Some(now);
        self.update_tier(now);
    }

    /// Apply an explicit simulated snapshot (for in-app thermal testing on desktop/QEMU).
    pub fn apply_override(&mut self, snapshot: HealthSnapshot, now: Instant) {
        self.provider = Box::new(MockHealthProvider { snapshot });
        self.snapshot = snapshot;
        self.last_poll = Some(now);
        // Immediate tier evaluation on explicit simulation override.
        self.tier = raw_entry_tier(snapshot);
        self.cool_since = None;
    }

    fn update_tier(&mut self, now: Instant) {
        let target = raw_entry_tier(self.snapshot);
        if target > self.tier {
            self.tier = target;
            self.cool_since = None;
            return;
        }
        if target == self.tier {
            self.cool_since = None;
            return;
        }
        // Step down only after meeting 5°C hysteresis and cooldown duration.
        let (cooled, required) = match self.tier {
            ThermalTier::Critical => (below(self.snapshot, 78.0, 40.0), Duration::from_secs(60)),
            ThermalTier::Hot => (below(self.snapshot, 70.0, 39.0), Duration::from_secs(60)),
            ThermalTier::Warm => (below(self.snapshot, 60.0, 35.0), Duration::from_secs(30)),
            ThermalTier::Normal => (false, Duration::ZERO),
        };
        if cooled {
            let start = *self.cool_since.get_or_insert(now);
            if now.duration_since(start) >= required {
                self.tier = target;
                self.cool_since = None;
            }
        } else {
            self.cool_since = None;
        }
    }

    pub fn policy(&self) -> PolicyFlags {
        let low_batt_shutdown = self.snapshot.batt_percent.is_some_and(|p| p <= 3 && !self.snapshot.charging);
        let eco = self.battery_saver || self.snapshot.batt_percent.is_some_and(|p| p <= 20 && !self.snapshot.charging);
        match self.tier {
            ThermalTier::Normal => PolicyFlags {
                tier: ThermalTier::Normal,
                allow_manga_prefetch: !eco,
                allow_bg_downloads: !eco && !self.offline_mode,
                allow_heavy_modal: !self.offline_mode,
                brightness_cap_pct: if eco { 50 } else { 100 },
                must_shutdown: low_batt_shutdown,
            },
            ThermalTier::Warm => PolicyFlags {
                tier: ThermalTier::Warm,
                allow_manga_prefetch: false,
                allow_bg_downloads: false,
                allow_heavy_modal: !self.offline_mode,
                brightness_cap_pct: if eco { 50 } else { 85 },
                must_shutdown: low_batt_shutdown,
            },
            ThermalTier::Hot => PolicyFlags {
                tier: ThermalTier::Hot,
                allow_manga_prefetch: false,
                allow_bg_downloads: false,
                allow_heavy_modal: false,
                brightness_cap_pct: 40,
                must_shutdown: low_batt_shutdown,
            },
            ThermalTier::Critical => PolicyFlags {
                tier: ThermalTier::Critical,
                allow_manga_prefetch: false,
                allow_bg_downloads: false,
                allow_heavy_modal: false,
                brightness_cap_pct: 25,
                must_shutdown: true,
            },
        }
    }
}

fn raw_entry_tier(s: HealthSnapshot) -> ThermalTier {
    let soc = s.soc_temp_c.unwrap_or(0.0);
    let batt = s.batt_temp_c.unwrap_or(0.0);
    if soc >= 85.0 || batt >= 45.0 {
        ThermalTier::Critical
    } else if soc >= 75.0 || batt >= 42.0 {
        ThermalTier::Hot
    } else if soc >= 65.0 || batt >= 38.0 {
        ThermalTier::Warm
    } else {
        ThermalTier::Normal
    }
}

fn below(s: HealthSnapshot, soc_max: f32, batt_max: f32) -> bool {
    s.soc_temp_c.is_none_or(|t| t < soc_max) && s.batt_temp_c.is_none_or(|t| t < batt_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thermal_tiers_shed_workloads_and_respect_hysteresis() {
        let t0 = Instant::now();
        let mut eng = ThermalPolicyEngine::new(Box::new(MockHealthProvider::from_env_value("normal")));
        assert_eq!(eng.policy().tier, ThermalTier::Normal);
        assert!(eng.policy().allow_manga_prefetch);

        // Escalate immediately to Hot.
        eng.provider = Box::new(MockHealthProvider::from_env_value("hot"));
        eng.poll_now(t0 + Duration::from_secs(10));
        let p = eng.policy();
        assert_eq!(p.tier, ThermalTier::Hot);
        assert!(!p.allow_manga_prefetch);
        assert!(!p.allow_heavy_modal);
        assert_eq!(p.brightness_cap_pct, 40);

        // Dropping to 72°C is not below 70°C hysteresis — must remain Hot.
        eng.provider = Box::new(MockHealthProvider {
            snapshot: HealthSnapshot { soc_temp_c: Some(72.0), batt_temp_c: Some(36.0), batt_percent: Some(70), charging: false, charge_inhibited: false },
        });
        eng.poll_now(t0 + Duration::from_secs(80));
        assert_eq!(eng.policy().tier, ThermalTier::Hot);

        // Dropping below 70°C starts 60s cooldown timer, then steps down.
        eng.provider = Box::new(MockHealthProvider::from_env_value("normal"));
        eng.poll_now(t0 + Duration::from_secs(90));
        assert_eq!(eng.policy().tier, ThermalTier::Hot);
        eng.poll_now(t0 + Duration::from_secs(155));
        assert_eq!(eng.policy().tier, ThermalTier::Normal);
    }

    #[test]
    fn critical_battery_triggers_shutdown() {
        let mut eng = ThermalPolicyEngine::new(Box::new(MockHealthProvider {
            snapshot: HealthSnapshot { soc_temp_c: Some(40.0), batt_temp_c: Some(30.0), batt_percent: Some(3), charging: false, charge_inhibited: false },
        }));
        assert!(eng.policy().must_shutdown);
        eng.provider = Box::new(MockHealthProvider {
            snapshot: HealthSnapshot { soc_temp_c: Some(40.0), batt_temp_c: Some(30.0), batt_percent: Some(3), charging: true, charge_inhibited: false },
        });
        eng.poll_now(Instant::now());
        assert!(!eng.policy().must_shutdown);
    }
}
