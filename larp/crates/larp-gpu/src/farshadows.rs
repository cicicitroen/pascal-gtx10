//! The sun's far shadow cascades as the player chooses them: the F10
//! menu's "Far shadows" line (`larp_hle::settings`), changed while the
//! title runs. Three choices:
//! - full: drawn every frame, as without any setting;
//! - one frame in three: the far cascades drawn one frame in three, their
//!   constants frozen with the atlas in the frames between
//!   (`LARP_SHADOW_FAR_EVERY=3` with `LARP_SHADOW_FAR_FREEZE=1`,
//!   `crate::draw`, `crate::shadowfreeze`);
//! - light: mesh draws left out of the two far cascades
//!   (`LARP_SKIP_SHADOW_MESH=far`).
//!
//! Left at default, the environment's variables decide, as before the
//! menu had the line (the launcher's choice at start).
//!
//! A change takes effect from the frame after the one being recorded: every
//! decision about a frame (its atlas cleared whole or not, its far draws
//! made or left out, its readers' constants frozen or not) is taken with
//! the frame's own choice, so no frame mixes two (a list of an earlier
//! frame translated later by a thread of ours keeps the earlier choice,
//! `crate::draw::recorded_frame`). Each change of what is done bumps a
//! generation: what the atlas and the freeze knew under another one (the
//! atlas's turns, the drawings on the card, the readers' views met) is
//! dropped at the first frame of the new one, and the far cascades are
//! drawn at once.

use std::sync::atomic::{AtomicU64, Ordering};

/// `LARP_SHADOW_FAR_EVERY`: the far cascades drawn one frame in `every`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FarEvery {
    /// One frame in this many (2 to 8).
    pub(crate) every: u64,
    /// The near cascades, drawn every frame: the cells before this one.
    pub(crate) keep: u32,
}

/// What is done to the far cascades in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Config {
    /// Drawn one frame in N (`LARP_SHADOW_FAR_EVERY`).
    pub(crate) every: Option<FarEvery>,
    /// Mesh draws kept in the cells before this one only
    /// (`LARP_SKIP_SHADOW_MESH`).
    pub(crate) mesh_keep: Option<u32>,
    /// The readers' constants frozen with the atlas from this cascade on
    /// (`LARP_SHADOW_FAR_FREEZE`; with `every` only).
    pub(crate) freeze: Option<usize>,
}

/// Nothing done: the title's far cascades drawn every frame.
pub(crate) const OFF: Config = Config { every: None, mesh_keep: None, freeze: None };

/// The cascades of the sun's atlas.
const CASCADES: u32 = 4;

/// The menu's choices, by their number: full, one frame in three, light.
pub const FULL: u32 = 0;
pub const ONE_IN_THREE: u32 = 1;
pub const LIGHT: u32 = 2;
const CHOICES: [Config; 3] = [
    OFF,
    Config { every: Some(FarEvery { every: 3, keep: 2 }), mesh_keep: None, freeze: Some(2) },
    Config { every: None, mesh_keep: Some(2), freeze: None },
];
/// The code of the environment's variables (the menu's default).
const ENVIRONMENT: u64 = 0xF;

/// `LARP_SHADOW_FAR_EVERY`'s value: unset, `0`, `1` or `off` for none; `N`
/// (2 to 8) for the cascades after the first two drawn one frame in N;
/// `N,keep=K` (or `N,K`) for those after the first K.
pub(crate) fn parse_far_every(raw: &str) -> Result<Option<FarEvery>, ()> {
    let v = raw.trim().to_ascii_lowercase();
    if matches!(v.as_str(), "" | "0" | "1" | "off" | "false" | "none") {
        return Ok(None);
    }
    let (n, keep) = match v.split_once(',') {
        Some((n, k)) => (n.trim(), Some(k.trim())),
        None => (v.as_str(), None),
    };
    let every: u64 = n.parse().map_err(|_| ())?;
    if !(2..=8).contains(&every) {
        return Err(());
    }
    let keep = match keep {
        None => 2,
        Some(k) => k.strip_prefix("keep=").or_else(|| k.strip_prefix("near=")).unwrap_or(k).trim().parse().map_err(|_| ())?,
    };
    Ok(Some(FarEvery { every, keep }))
}

/// `LARP_SKIP_SHADOW_MESH`'s value: the cascades whose mesh draws are kept
/// (the nearest ones), `None` for all of them (unset, `0`, `off`). `far`
/// (or `1`, `on`) keeps two, `keep=N` keeps N, `all` none.
pub(crate) fn parse_mesh_keep(raw: &str) -> Result<Option<u32>, ()> {
    let v = raw.trim().to_ascii_lowercase();
    match v.as_str() {
        "" | "0" | "off" | "false" | "none" => Ok(None),
        "1" | "on" | "true" | "far" | "near" | "smart" => Ok(Some(2)),
        "all" => Ok(Some(0)),
        _ => v.strip_prefix("keep=").or_else(|| v.strip_prefix("near=")).and_then(|n| n.parse().ok()).map(Some).ok_or(()),
    }
}

/// `LARP_SHADOW_FAR_FREEZE`'s value: on or off.
fn parse_freeze(raw: &str) -> Result<bool, ()> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" | "false" | "none" => Ok(false),
        "1" | "on" | "true" => Ok(true),
        _ => Err(()),
    }
}

/// The freeze's first cascade with `every`, if it can be on.
fn freeze_with(every: Option<FarEvery>) -> Option<usize> {
    every.map(|far| far.keep).filter(|keep| (1..CASCADES).contains(keep)).map(|keep| keep as usize)
}

/// What the environment's variables ask for: read once, said in the log.
pub(crate) fn environment() -> Config {
    static ENV: std::sync::OnceLock<Config> = std::sync::OnceLock::new();
    *ENV.get_or_init(|| {
        let var = |name: &str| std::env::var(name).ok();
        let mesh_keep = var("LARP_SKIP_SHADOW_MESH").and_then(|raw| match parse_mesh_keep(&raw) {
            Ok(Some(keep)) => {
                tracing::info!(keep, "shadows: the sun's far cascades left out for mesh draws (LARP_SKIP_SHADOW_MESH)");
                Some(keep)
            }
            Ok(None) => None,
            Err(()) => {
                tracing::warn!(value = raw, "LARP_SKIP_SHADOW_MESH: not a value (off, far, all, keep=N), ignored");
                None
            }
        });
        let every = var("LARP_SHADOW_FAR_EVERY").and_then(|raw| match parse_far_every(&raw) {
            Ok(Some(far)) => {
                tracing::info!(
                    every = far.every,
                    near = far.keep,
                    "shadows: the sun's far cascades drawn one frame in `every`, the `near` first ones every frame \
                     (LARP_SHADOW_FAR_EVERY)"
                );
                Some(far)
            }
            Ok(None) => None,
            Err(()) => {
                tracing::warn!(value = raw, "LARP_SHADOW_FAR_EVERY: not a value (off, N from 2 to 8, N,keep=K), ignored");
                None
            }
        });
        let freeze = var("LARP_SHADOW_FAR_FREEZE").and_then(|raw| match parse_freeze(&raw) {
            Ok(false) => None,
            Err(()) => {
                tracing::warn!(value = raw, "LARP_SHADOW_FAR_FREEZE: not a value (1 or off), ignored");
                None
            }
            Ok(true) if every.is_none() => {
                tracing::warn!("LARP_SHADOW_FAR_FREEZE: needs LARP_SHADOW_FAR_EVERY, ignored");
                None
            }
            Ok(true) => {
                let first = freeze_with(every);
                if let Some(near) = first {
                    tracing::info!(
                        near,
                        "shadows: the far cascades' constants frozen with the atlas in the frames it rests \
                         (LARP_SHADOW_FAR_FREEZE, 7th version: draws' views taken to rounding, views paired by their offsets)"
                    );
                }
                first
            }
        });
        Config { every, mesh_keep, freeze }
    })
}

/// The config of a mode's code, `env` being the environment's.
fn config_of(mode: u64, env: Config) -> Config {
    match mode {
        0..=2 => CHOICES[mode as usize],
        _ => env,
    }
}

/// The choice as it stands: the mode asked (`now`, a choice's number or
/// [`ENVIRONMENT`]), the one before it (`was`), the frames from which `now`
/// holds (`from`; earlier ones keep `was`), and the generation of `now`'s
/// config (bumped when a change changes what is done).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Switch {
    now: u64,
    was: u64,
    generation: u64,
    from: u64,
}

impl Switch {
    const START: Switch = Switch { now: ENVIRONMENT, was: ENVIRONMENT, generation: 0, from: 0 };

    /// In one word: `now` bits 0..4, `was` 4..8, `generation` 8..32, `from` 32..64.
    const fn pack(self) -> u64 {
        (self.now & 0xF) | (self.was & 0xF) << 4 | (self.generation & 0xFF_FFFF) << 8 | self.from << 32
    }

    const fn unpack(w: u64) -> Switch {
        Switch { now: w & 0xF, was: w >> 4 & 0xF, generation: w >> 8 & 0xFF_FFFF, from: w >> 32 }
    }

    /// The mode and the generation of `frame`.
    fn at(self, frame: u64, env: Config) -> (u64, u64) {
        if frame >= self.from || self.was == self.now {
            (self.now, self.generation)
        } else if config_of(self.was, env) == config_of(self.now, env) {
            (self.was, self.generation)
        } else {
            (self.was, self.generation.saturating_sub(1))
        }
    }

    /// Once `frame` is [`SETTLED`] frames past the change, no list of a
    /// frame before it is still to come (lists of two frames at most are
    /// translated at once): the change is over, `was` is `now`.
    fn settled(self, frame: u64) -> Option<Switch> {
        (self.was != self.now && frame >= self.from.saturating_add(SETTLED)).then_some(Switch { was: self.now, ..self })
    }

    /// `mode` asked while `frame` is being recorded: from the next frame on.
    /// The frames before keep the mode they have (a change asked again
    /// before the last one took effect replaces it).
    fn asked(self, mode: u64, frame: u64, env: Config) -> Switch {
        let (was, generation) = self.at(frame, env);
        let generation = if config_of(mode, env) == config_of(was, env) { generation } else { generation + 1 };
        Switch { now: mode, was, generation, from: (frame + 1).min(u64::from(u32::MAX)) }
    }
}

static SWITCH: AtomicU64 = AtomicU64::new(Switch::START.pack());

/// Frames after a change before it is over ([`Switch::settled`]); as many
/// as the atlas keeps its decisions for (`crate::draw` `DECIDED`).
const SETTLED: u64 = 8;

/// What is done to the far cascades in `frame`, and its generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Now {
    pub(crate) config: Config,
    pub(crate) generation: u64,
}

/// What is done to the far cascades in the frame `frame` gives
/// (`crate::draw::recorded_frame`), asked only while a change is under way
/// (this is asked at every constant view a bind walks).
pub(crate) fn at(frame: impl FnOnce() -> u64) -> Now {
    let env = environment();
    let s = Switch::unpack(SWITCH.load(Ordering::Acquire));
    let (mode, generation) = if s.was == s.now {
        (s.now, s.generation)
    } else {
        let frame = frame();
        if let Some(settled) = s.settled(frame) {
            // Later asks take the quick way again (a failed exchange: a
            // change asked meanwhile, settled later).
            let _ = SWITCH.compare_exchange(s.pack(), settled.pack(), Ordering::AcqRel, Ordering::Relaxed);
        }
        s.at(frame, env)
    };
    Now { config: config_of(mode, env), generation }
}

/// Whether anything is done to the far cascades in a frame now or in the
/// frames still under the choice before (draws then look at their target's
/// size).
pub(crate) fn touched() -> bool {
    let env = environment();
    let s = Switch::unpack(SWITCH.load(Ordering::Acquire));
    config_of(s.now, env) != OFF || config_of(s.was, env) != OFF
}

/// The menu's choice (`FULL`, `ONE_IN_THREE`, `LIGHT`; `None`: the
/// environment's variables), from the frame after the one being recorded.
pub fn ask(choice: Option<u32>) {
    let mode = choice.filter(|&c| c <= LIGHT).map_or(ENVIRONMENT, u64::from);
    let env = environment();
    let frame = crate::draw::frame_now();
    let mut said = Switch::START;
    let _ = SWITCH.fetch_update(Ordering::AcqRel, Ordering::Acquire, |w| {
        said = Switch::unpack(w).asked(mode, frame, env);
        Some(said.pack())
    });
    tracing::info!(
        "shadows: far shadows {} from frame {} (generation {})",
        name(config_of(mode, env)),
        said.from,
        said.generation
    );
}

/// A config's name for the log.
fn name(config: Config) -> String {
    match CHOICES.iter().position(|c| *c == config) {
        Some(0) => "full".to_owned(),
        Some(1) => "one frame in three, frozen".to_owned(),
        Some(_) => "light (no mesh in the far cascades)".to_owned(),
        None => format!("{config:?}"),
    }
}

/// The menu's choice the environment's variables amount to, if one.
pub fn from_environment() -> Option<u32> {
    let env = environment();
    CHOICES.iter().position(|c| *c == env).map(|i| i as u32)
}

/// The menu's line: nothing to say.
pub fn status() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY3: Config = CHOICES[1];
    const LIGHTER: Config = CHOICES[2];

    #[test]
    fn the_launchers_variables_are_the_menus_choices() {
        // `GTX10_OMBRES=far`: LARP_SKIP_SHADOW_MESH=far.
        assert_eq!(Config { every: None, mesh_keep: parse_mesh_keep("far").unwrap(), freeze: None }, LIGHTER);
        // LARP_SHADOW_FAR_EVERY=3 and LARP_SHADOW_FAR_FREEZE=1.
        let every = parse_far_every("3").unwrap();
        assert!(parse_freeze("1").unwrap());
        assert_eq!(Config { every, mesh_keep: None, freeze: freeze_with(every) }, EVERY3);
        assert_eq!(parse_mesh_keep("keep=3"), Ok(Some(3)));
        assert_eq!(parse_mesh_keep("all"), Ok(Some(0)));
        assert_eq!(parse_mesh_keep("x"), Err(()));
        assert_eq!(parse_freeze("2"), Err(()));
        // A freeze with every near cascade kept has nothing to freeze.
        assert_eq!(freeze_with(Some(FarEvery { every: 2, keep: 4 })), None);
    }

    #[test]
    fn the_switch_fits_its_word() {
        let s = Switch { now: 2, was: ENVIRONMENT, generation: 0xAB_CDEF, from: 0xFFFF_FFFF };
        assert_eq!(Switch::unpack(s.pack()), s);
        assert_eq!(Switch::unpack(Switch::START.pack()), Switch::START);
    }

    #[test]
    fn a_change_holds_from_the_next_frame() {
        let env = EVERY3;
        // At start: the environment's.
        let s = Switch::START;
        assert_eq!(s.at(0, env), (ENVIRONMENT, 0));
        // Full asked while frame 10 is recorded: frame 10 (and a list of
        // frame 9 translated late) keep the frozen turns, 11 on is full,
        // under a new generation.
        let s = s.asked(u64::from(FULL), 10, env);
        assert_eq!(s.at(9, env), (ENVIRONMENT, 0));
        assert_eq!(s.at(10, env), (ENVIRONMENT, 0));
        assert_eq!(s.at(11, env), (0, 1));
        assert_eq!(s.at(500, env), (0, 1));
        // Light at 20, then back to one frame in three at 30: each a new
        // generation (what the atlas and the freeze knew is dropped).
        let s = s.asked(u64::from(LIGHT), 20, env);
        assert_eq!((s.at(20, env), s.at(21, env)), ((0, 1), (2, 2)));
        let s = s.asked(u64::from(ONE_IN_THREE), 30, env);
        assert_eq!((s.at(30, env), s.at(31, env)), ((2, 2), (1, 3)));
        assert_eq!(config_of(s.at(31, env).0, env), EVERY3);
    }

    #[test]
    fn the_same_thing_asked_again_keeps_its_generation() {
        // The launcher's variables are one frame in three: picking it in the
        // menu changes nothing on the card, the atlas keeps its turns.
        let env = EVERY3;
        let s = Switch::START.asked(u64::from(ONE_IN_THREE), 10, env);
        assert_eq!(s.at(10, env), (ENVIRONMENT, 0));
        assert_eq!(s.at(11, env), (1, 0));
        let s = s.asked(ENVIRONMENT, 40, env);
        assert_eq!(s.at(41, env), (ENVIRONMENT, 0));
    }

    #[test]
    fn a_change_asked_before_the_last_took_effect_replaces_it() {
        // Two steps of the menu within a frame: light then full, both while
        // frame 10 is recorded. Frame 10 keeps one frame in three; light was
        // never in effect.
        let env = EVERY3;
        let s = Switch::START.asked(u64::from(LIGHT), 10, env);
        let s = s.asked(u64::from(FULL), 10, env);
        assert_eq!(s.at(10, env), (ENVIRONMENT, 0));
        assert_eq!(s.at(11, env), (0, 1));
        // And back to what frame 10 has: the same generation.
        let s = s.asked(ENVIRONMENT, 10, env);
        assert_eq!((s.at(10, env), s.at(11, env)), ((ENVIRONMENT, 0), (ENVIRONMENT, 0)));
    }

    #[test]
    fn a_change_is_over_eight_frames_on() {
        let env = EVERY3;
        let s = Switch::START.asked(u64::from(LIGHT), 10, env);
        assert_eq!(s.settled(11), None);
        assert_eq!(s.settled(18), None);
        let over = s.settled(19).expect("over");
        assert_eq!((over.now, over.was, over.generation), (u64::from(LIGHT), u64::from(LIGHT), 1));
        assert_eq!(over.at(19, env), s.at(19, env));
        assert_eq!(over.settled(30), None);
        // The next change starts from it.
        let next = over.asked(u64::from(FULL), 40, env);
        assert_eq!((next.at(40, env), next.at(41, env)), ((2, 1), (0, 2)));
    }

    #[test]
    fn the_names_of_the_choices() {
        assert_eq!(name(OFF), "full");
        assert_eq!(name(EVERY3), "one frame in three, frozen");
        assert!(name(LIGHTER).starts_with("light"));
    }
}
