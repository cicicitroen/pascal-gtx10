//! `LARP_SHADOW_FAR_FREEZE` (GTX10 pack; off by default; only with
//! `LARP_SHADOW_FAR_EVERY`): in the frames where the far cascades of the
//! sun's shadow atlas rest (not drawn, `crate::draw`), the passes that read
//! the atlas are given the far cascades' scales and offsets of the drawing
//! the atlas holds, moved by the camera's own motion since, so that what
//! they look up matches what the atlas holds. Without it the readers take
//! the cascades the title fitted anew for the frame, around another centre
//! (the shadows slide, or vanish when the depth range moved).
//!
//! What the title keeps where, read from a capture (11/12/2026, frames
//! 6445 to 7537, `LARP_DUMP_DRAW_BYTES`), for this title only:
//! - The readers (some 300 programs a frame: lighting, transparents…) read
//!   the cascades in one 656-byte constant view of a table, which the title
//!   writes on the CPU for each frame, in its graphics heap: words 0..12
//!   three rows whose columns `M` are the light's axes; for cascade `i`,
//!   scale `s_i` at word `36 + 4i` (x, y, depth, 1 / depth) and offset
//!   `o_i` at word `52 + 4i` (x, y, depth, `i`). Positions are taken from
//!   the camera: `o_i = s_i * M (C_i - cam) + c` with `c` = (0, 0, 0.5),
//!   `C_i` the cascade's centre in the world.
//! - The draws to cell `i` of the atlas read a 480-byte view: the same axes
//!   (signs aside) at words 0..12, the scale `2 s_i` at words 16 and 21 and
//!   `-s_i` in depth at word 26, (-0, -0, 0.5, 1) at words 28..32, the
//!   centre `C_i` at words 48..51. These words are the title's products,
//!   rounded: the 0.5 comes out one unit in the last place below it in one
//!   view in six (`0x3effffff`), and the scales one unit off the readers'.
//!
//! So a view of frame `t` looks up the far cascade `i` the atlas holds, of
//! a drawing `d`, with `s_i(d)` and
//! `o' = s_i(d) * M (C_i(d) - C_0(t)) + s_i(d) / s_0(t) * (o_0(t) - c) + c`,
//! which the capture checks to 3e-7 on drawn frames (the title's own
//! offsets).
//!
//! Which drawing the atlas holds is taken from what the card is sent, not
//! from frame numbers (6th version): a draw to a far cell (its viewport
//! says which, `crate::draw`) puts its cascade's drawing on the card at its
//! list's submission ([`CARD`]). The card queue runs the lists in that
//! order, so a view dealt with at the submission of a list after it is read
//! on an atlas holding it; a readers' view is dealt with at each submission
//! of a list that binds it, as long as the card changes.
//!
//! 7th version (11/12/2026). The 6th still flickered in play: far shadows
//! out of place for one frame, or for three (one turn of the drawing). The
//! capture's bytes say why, and the tests replay them:
//! - It took a draw's view for a cascade's only with 0.5 to the bit at word
//!   30. A far drawing whose view had it rounded never reached the card:
//!   the views of its three frames were moved to the drawing before, a turn
//!   old. A cascade 0 whose view had it rounded left its frame without a
//!   camera: in a resting frame its views stayed as the title wrote them,
//!   on an atlas that held an older drawing (whole texels aside, and the
//!   depth off). The play's line counted both (far drawings put on the card
//!   0.51 to 0.63 a frame for 0.67, a fifth of the views with no cascade 0
//!   draw of their frame) wherever the title's rounding fell that way. Now
//!   the 0.5 is taken to rounding; a view with the sun's axes that still is
//!   not a cascade's is counted, and a far cascade drawn with one is held
//!   unknown (its readers keep the title's words) instead of being taken
//!   for the drawing before.
//! - A view's frame was the one of its axes, and a far drawing with the
//!   view's axes was taken for its own frame's and the view left as
//!   written. When the camera hardly moves, frames share their axes to the
//!   bit (the line counts them: 0.6 a frame at a standstill): resting
//!   frames' views were left as written on another frame's drawing. Now a
//!   view is paired with the cascade 0 and cascade 1 draws whose centres
//!   lie apart as its own offsets say ([`paired`]: its frame's do within
//!   9e-6 m in the capture, another frame's are 0.018 m off at least), and
//!   a far cascade keeps the title's words only where they are those worked
//!   out from the drawing on the card ([`moved`]).
//! - The note that kept a list from putting a far cell on the card twice
//!   kept 3 bits of its centre: now the list's number and the whole cell.
//!
//! Where: both views lie in the title's graphics heap, which the card reads
//! where it is (`crate::heapfeed`, the fed heap: a table's constant view
//! there is read in the heap view, no copy of the list's). So the views are
//! seen where a bind walks a table's entries (`draw.rs` `list_entry`), and
//! the readers' bytes are changed in title memory itself (the title writes
//! the view once for its frame and never reads it back), as the layer's own
//! write that goes up to the card buffer (`crate::watch::our_write`), ahead
//! of the submission.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use crate::host::HostList;

/// The readers' view, in bytes and 32-bit words.
const READER: usize = 656;
const READER_WORDS: usize = READER / 4;
/// The view of the draws to the atlas.
const WRITER: usize = 480;

/// The cascades of the atlas.
const CASCADES: usize = 4;

/// Counts since the last line ([`line`]).
mod at {
    /// Constant views of 480 and 656 bytes seen at binds; of them the
    /// cascades' draws' views recognised, those with the sun's axes in a
    /// draw to the atlas that are not a cascade's, the readers' views
    /// recognised; far cascades' drawings put on the card, and those whose
    /// view was not recognised (held unknown); readers' views met anew.
    pub(super) const SEEN_480: usize = 0;
    pub(super) const CELLS: usize = 1;
    pub(super) const UNRECOGNISED: usize = 2;
    pub(super) const FAR: usize = 3;
    pub(super) const FAR_UNSEEN: usize = 4;
    pub(super) const SEEN_656: usize = 5;
    pub(super) const READERS: usize = 6;
    pub(super) const NEW: usize = 7;
    /// Readers' views, at the first submission that dealt with them: the
    /// title's words are those of the drawings on the card (left as
    /// written), changed; changed again at a later submission (the card
    /// changed between).
    pub(super) const OWN: usize = 8;
    pub(super) const PATCHED: usize = 9;
    pub(super) const AGAIN: usize = 10;
    /// Readers' views left as written: no cascade 0 and cascade 1 draws
    /// with their axes and scales seen (once a view: looked for again at
    /// the next submission), none of them agreeing with the view's offsets,
    /// and for a far cascade: the sun turned since its drawing, half a cell
    /// or more off (a cut), no drawing on the card yet, a drawing whose
    /// view was not recognised, the drawing's scale not the view's
    /// cascade's; the title's bytes changed meanwhile.
    pub(super) const NO_NEAR: usize = 11;
    pub(super) const NEAR_DIFFERS: usize = 12;
    pub(super) const TURNED: usize = 13;
    pub(super) const CUT: usize = 14;
    pub(super) const NO_CARD: usize = 15;
    pub(super) const BLIND: usize = 16;
    pub(super) const OTHER_CELL: usize = 17;
    pub(super) const UNREAD: usize = 18;
    /// A cascade 0 draw with the axes of another one noted, about another
    /// centre: two frames the axes do not tell apart (the sun still). And
    /// the views paired among such frames whose offsets more than one of
    /// them agrees with, a millimetre or more apart.
    pub(super) const SAME_AXES: usize = 19;
    pub(super) const AMBIGUOUS: usize = 20;
    pub(super) const N: usize = 21;
}
static COUNTS: [AtomicU64; at::N] = [const { AtomicU64::new(0) }; at::N];
/// The largest change of an offset among the changed views (per line), in
/// millionths of a cell.
static MOST_MOVED: AtomicU64 = AtomicU64::new(0);

fn count(i: usize) {
    COUNTS[i].fetch_add(1, Relaxed);
}

/// A counter's name, for the capture's lines ([`note`]).
fn name(i: usize) -> &'static str {
    match i {
        at::NO_NEAR => "no cascade 0 and 1 draws of its frame",
        at::NEAR_DIFFERS => "cascades 0 and 1 of its axes do not agree with its offsets",
        at::TURNED => "sun turned",
        at::CUT => "cut",
        at::NO_CARD => "no far drawing on the card",
        at::BLIND => "the far drawing's view was not recognised",
        at::OTHER_CELL => "the drawing's scale is not the cascade's",
        _ => "?",
    }
}

/// In a build with diagnostics, what became of a readers' view, as a line
/// of the captured frame's operations (`frame-<n>-ops.txt`, F7).
fn note(block: &Block, what: impl FnOnce() -> String) {
    note_in(0, block, what);
}

/// [`note`], in the line of a list (its first bind).
fn note_in(list: usize, block: &Block, what: impl FnOnce() -> String) {
    #[cfg(feature = "diagnostics")]
    crate::capture::op(list, || format!("shadowfreeze: readers' view {:#x} (axes {:08x}): {}", block.address, block.words[0] & 0x7fff_ffff, what()));
    #[cfg(not(feature = "diagnostics"))]
    let _ = (list, block, what);
}

/// Whether it is on in the frame being recorded (`LARP_SHADOW_FAR_FREEZE`,
/// or the far shadows' "one frame in three" choice, `crate::farshadows`):
/// the first cascade it freezes (the near ones are drawn every frame) and
/// the choice's generation, `None` when off.
fn first_far() -> Option<(usize, u64)> {
    let now = crate::farshadows::at(crate::draw::recorded_frame);
    now.config.freeze.map(|far| (far, now.generation))
}

/// The generation of the far shadows' choice what is kept here was seen
/// under ([`renew`]).
static GENERATION: AtomicU64 = AtomicU64::new(0);
static RENEWING: Mutex<()> = Mutex::new(());

/// Under the generation `generation` of the far shadows' choice: if what is kept
/// here was seen under an earlier one, it is dropped (the frames between
/// drew the far cells with nothing seen: the card's drawings are no longer
/// what the atlas holds, and the near cells and the readers' views are of
/// old frames). The new choice's first frame draws the far cells
/// (`crate::draw` `Atlas::under`), which puts them on the card again.
fn renew(generation: u64) {
    if GENERATION.load(Relaxed) >= generation {
        return;
    }
    let _one = RENEWING.lock().unwrap_or_else(|e| e.into_inner());
    if GENERATION.load(Relaxed) >= generation {
        return;
    }
    renewed(&mut CARD.lock().unwrap_or_else(|e| e.into_inner()), &mut NEAR.lock().unwrap_or_else(|e| e.into_inner()));
    BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    GENERATION.store(generation, Relaxed);
}

/// The card and the near cells as at start; their counts of changes go on
/// (a view dealt with before is dealt with again).
fn renewed(card: &mut Card, near: &mut Near) {
    card.held = [Held::Nothing; CASCADES];
    card.by = [0; CASCADES];
    card.changes += 1;
    near.cells = [Vec::new(), Vec::new()];
    near.changes += 1;
}

/// Whether it is on (a bind's table walk asks before it looks at a
/// constant view).
pub(crate) fn on() -> bool {
    first_far().is_some()
}

fn f(w: u32) -> f64 {
    f64::from(f32::from_bits(w))
}

/// The light's axes' words, signs aside (words 0..3, 4..7, 8..11 of both
/// views).
fn axes(w: &[u32]) -> [u32; 9] {
    [0, 1, 2, 4, 5, 6, 8, 9, 10].map(|i| w[i] & 0x7fff_ffff)
}

/// Whether two sets of axes are the same light's, a slow turn of the sun
/// apart at most.
fn close(a: &[u32; 9], b: &[u32; 9]) -> bool {
    a.iter().zip(b).all(|(a, b)| (f(*a) - f(*b)).abs() <= 1e-3)
}

/// A draw's view of a cascade of the atlas: its axes, its scale across,
/// the readers' scale words of the cascade (x, y, depth, 1 / depth; the
/// title's own are a unit in the last place off at times), its centre.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Cell {
    axes: [u32; 9],
    across: f64,
    scale: [u32; 4],
    centre: [f64; 3],
}

/// How far from 0.5 the depth constant of a cascade's draws' view (word 30)
/// may be: the title's product gives 0.5 or `0x3effffff`, 3e-8 below.
const HALF_WITHIN: f64 = 1e-6;

/// The cell of a draw that reads `w` (a 480-byte view), if it is one.
fn cell(w: &[u32]) -> Option<Cell> {
    let ends = w[28] & 0x7fff_ffff == 0
        && w[29] & 0x7fff_ffff == 0
        && (f(w[30]) - 0.5).abs() <= HALF_WITHIN
        && w[31] == 1.0f32.to_bits()
        && w[15] == 1.0f32.to_bits()
        && w[51] == 1.0f32.to_bits();
    let across = f(w[16]);
    let half = |w: u32| (f32::from_bits(w) / 2.0).to_bits();
    // Depth: `-s` in the draws' view; the readers' 4th word is `1 / s`.
    let depth = f32::from_bits(w[26]);
    let scale = [half(w[16]), half(w[21]), (-depth).to_bits(), (1.0 / -depth).to_bits()];
    let centre = [f(w[48]), f(w[49]), f(w[50])];
    (ends && across > 0.0 && across.is_finite() && depth < 0.0 && depth.is_finite() && centre.iter().all(|c| c.is_finite()))
        .then(|| Cell { axes: axes(w), across, scale, centre })
}

/// The cells of the latest draws to the near cascades 0 and 1 (drawn every
/// frame), the latest last, and how many times they changed. A frame's own
/// are told from another's by the readers' view itself ([`paired`]), not by
/// the order they came in: lists of two frames are translated at once.
struct Near {
    cells: [Vec<Cell>; 2],
    changes: u64,
}

static NEAR: Mutex<Near> = Mutex::new(Near { cells: [Vec::new(), Vec::new()], changes: 0 });
/// Two a frame at most: some twenty frames.
const NEAR_KEPT: usize = 48;

/// A draw to the near cell `i` (`i` below the first far one) has `c`.
fn near_drawn(i: usize, c: Cell) {
    let mut near = NEAR.lock().unwrap_or_else(|e| e.into_inner());
    note_near(&mut near, i, c);
}

fn note_near(near: &mut Near, i: usize, c: Cell) {
    let Some(cells) = near.cells.get_mut(i) else {
        return;
    };
    if cells.contains(&c) {
        return;
    }
    if i == 0 && cells.iter().any(|k| k.axes == c.axes) {
        count(at::SAME_AXES);
    }
    if cells.len() >= NEAR_KEPT {
        cells.remove(0);
    }
    cells.push(c);
    near.changes += 1;
}

/// What the card's atlas holds of a far cascade after the lists submitted
/// so far.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Held {
    /// No draw to it seen yet.
    Nothing,
    /// A drawing whose view was not recognised: which, unknown.
    Unseen,
    /// The drawing of this cell.
    Drawing(Cell),
}

/// The far cascades' drawings the card's atlas holds after the lists
/// submitted so far (a draw's cell, put there at its list's submission),
/// the number of the list that drew each (`HostList::id`; `0`: none), and
/// how many times it changed.
#[derive(Clone, Copy)]
struct Card {
    held: [Held; CASCADES],
    by: [u64; CASCADES],
    changes: u64,
}

static CARD: Mutex<Card> = Mutex::new(Card { held: [Held::Nothing; CASCADES], by: [0; CASCADES], changes: 0 });

/// The list `list` draws `held` to the far cascade `i`; whether that is
/// news to the card. A view not recognised in a list that draws a cell it
/// knows there too says nothing (another view of the same draws).
fn put(card: &mut Card, i: usize, held: Held, list: u64) -> bool {
    match held {
        Held::Drawing(_) => card.by[i] = list,
        _ if card.by[i] == list => return false,
        _ => {}
    }
    if card.held[i] == held {
        return false;
    }
    card.held[i] = held;
    card.changes += 1;
    true
}

/// At the submission of the list `list`, which draws `held` to the far
/// cell `i`.
fn far_submitted(i: usize, held: Held, list: u64) {
    let mut card = CARD.lock().unwrap_or_else(|e| e.into_inner());
    if put(&mut card, i, held, list) {
        count(if matches!(held, Held::Drawing(_)) { at::FAR } else { at::FAR_UNSEEN });
    }
}

thread_local! {
    /// The last far cell this thread had put on the card at a list's
    /// submission: the list's number (`HostList::id`), the cell and what
    /// was drawn, whole (a list binds a cell's view at many draws).
    static LAST_FAR: std::cell::Cell<Option<(u64, usize, Held)>> = const { std::cell::Cell::new(None) };
}

/// The readers' view of a frame, at its address in title memory.
struct Block {
    address: u64,
    /// As the title wrote it.
    words: [u32; READER_WORDS],
    state: Mutex<Dealt>,
    /// The number of the list whose submission is to deal with it, if one
    /// is (`0`: none).
    list: AtomicU64,
}

/// What became of a readers' view.
struct Dealt {
    /// Its words as title memory holds them (the title's, or ours).
    now: [u32; READER_WORDS],
    /// The card's and the near cells' counts of changes it was dealt with
    /// under.
    under: Option<(u64, u64)>,
    /// Its frame's cascade 0, once found.
    first: Option<Cell>,
    /// Counted in the line (at the first submission that dealt with it);
    /// waited for its frame's near cascades' draws (counted once).
    counted: bool,
    waited: bool,
    /// The title wrote the place again: left alone.
    gone: bool,
}

/// Whether `w` (656 bytes) is the readers' view: the cascades' numbers in
/// their offsets' last word, the atlas's size (cells of a square, four of
/// them in a column), the scales positive.
fn is_reader(w: &[u32]) -> bool {
    let numbered = (0..CASCADES).all(|i| w[52 + 4 * i + 3] == (i as f32).to_bits());
    let cell = f(w[84]);
    let atlas = cell > 0.0 && w[85] == w[84] && w[92] == w[84] && f(w[93]) == 4.0 * cell;
    let scaled = (0..CASCADES).all(|i| f(w[36 + 4 * i]) > 0.0);
    numbered && atlas && scaled
}

/// The readers' views met lately (as the title wrote them, and as the
/// layer did).
static BLOCKS: Mutex<Vec<Arc<Block>>> = Mutex::new(Vec::new());
/// A few dozen readers' views a frame (seen in play, 11/12).
const BLOCKS_KEPT: usize = 128;

/// A bind of `list` names a table's constant view of `size` bytes at title
/// `address`, in a draw to the cell `atlas_cell` of the sun's atlas if it
/// is one:
/// a draw's view of a near cascade is noted, of a far one put on the card
/// at the list's submission; for the readers' view, a step at the list's
/// submission deals with it.
pub(crate) fn seen(list: &HostList, address: u64, size: u32, atlas_cell: Option<u32>) {
    let size = size as usize;
    if size != READER && size != WRITER {
        return;
    }
    let Some((far, generation)) = first_far() else {
        return;
    };
    renew(generation);
    count(if size == WRITER { at::SEEN_480 } else { at::SEEN_656 });
    if address == 0 || crate::pieces::holds(address, size as u64) {
        return;
    }
    let mut bytes = [0u8; READER];
    {
        // Its source in place, as a fill reads it (`crate::safecopy`); the
        // title writes such a range before it binds it (`crate::fillclose`).
        let _read = crate::safecopy::step();
        crate::host::copy_mapped(bytes.as_mut_ptr(), address as *const u8, size, false);
    }
    let mut words = [0u32; READER_WORDS];
    for (w, b) in words.iter_mut().zip(bytes.chunks_exact(4)) {
        *w = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    }
    let at_list = list.id();
    if size == WRITER {
        let Some(i) = atlas_cell.map(|i| i as usize).filter(|&i| i < CASCADES) else {
            return;
        };
        let held = match cell(&words[..WRITER / 4]) {
            Some(c) => {
                count(at::CELLS);
                if i < far {
                    near_drawn(i, c);
                    return;
                }
                Held::Drawing(c)
            }
            None => {
                // Another light's draw to an atlas of its own, unless the
                // axes are the sun's: then a cascade's view this does not
                // know, and what the cell holds from here on is unknown.
                let the_suns = {
                    let near = NEAR.lock().unwrap_or_else(|e| e.into_inner());
                    let latest = near.cells[0].last().or(near.cells[1].last()).map(|c| c.axes);
                    latest.is_some_and(|sun| close(&sun, &axes(&words)))
                };
                if !the_suns {
                    return;
                }
                count(at::UNRECOGNISED);
                if i < far {
                    return;
                }
                Held::Unseen
            }
        };
        let key = (at_list, i, held);
        if LAST_FAR.with(|l| l.replace(Some(key))) != Some(key) {
            list.defer_host(move || far_submitted(i, held, at_list));
        }
        return;
    }
    if !is_reader(&words) {
        return;
    }
    count(at::READERS);
    let block = {
        let mut blocks = BLOCKS.lock().unwrap_or_else(|e| e.into_inner());
        let known = blocks.iter().find(|b| {
            b.address == address && (b.words == words || b.state.lock().unwrap_or_else(|e| e.into_inner()).now == words)
        });
        match known {
            Some(b) => b.clone(),
            None => {
                if blocks.len() >= BLOCKS_KEPT {
                    blocks.remove(0);
                }
                let b = Arc::new(Block {
                    address,
                    words,
                    state: Mutex::new(Dealt { now: words, under: None, first: None, counted: false, waited: false, gone: false }),
                    list: AtomicU64::new(0),
                });
                blocks.push(b.clone());
                count(at::NEW);
                note_in(std::ptr::from_ref(list) as usize, &b, || "first bound".to_owned());
                b
            }
        }
    };
    if block.state.lock().unwrap_or_else(|e| e.into_inner()).gone {
        return;
    }
    if block.list.swap(at_list, Relaxed) != at_list {
        list.defer_host(move || {
            block.list.store(0, Relaxed);
            submitted(&block, far);
        });
    }
}

/// At the submission of a list that binds the readers' view `block`: its
/// far cascades are given the drawings the card holds, moved to its own
/// frame's camera (where the title's words are those already: left), if
/// the card or the near cells seen changed since the last time.
fn submitted(block: &Block, far: usize) {
    let mut dealt = block.state.lock().unwrap_or_else(|e| e.into_inner());
    if dealt.gone {
        return;
    }
    let card = *CARD.lock().unwrap_or_else(|e| e.into_inner());
    let (found, near_changes) = {
        let near = NEAR.lock().unwrap_or_else(|e| e.into_inner());
        if dealt.under == Some((card.changes, near.changes)) {
            return;
        }
        (paired(&block.words, &near, far), near.changes)
    };
    let (first, ambiguous) = match (found, dealt.first) {
        (Ok(found), _) => found,
        // Paired before, its cells no longer kept: the same camera.
        (Err(_), Some(first)) => (first, false),
        (Err(why), None) => {
            // Its frame's near cascades' draws may come in a later list.
            if !dealt.waited {
                dealt.waited = true;
                count(why);
                note(block, || format!("waits: {}", name(why)));
            }
            return;
        }
    };
    let first_time = !dealt.counted;
    dealt.counted = true;
    dealt.under = Some((card.changes, near_changes));
    dealt.first = Some(first);
    if first_time && ambiguous {
        count(at::AMBIGUOUS);
    }
    let (out, left, most) = moved(&block.words, &first, &card.held, far);
    if first_time && let Some(why) = left {
        count(why);
        note(block, || format!("a far cascade left: {}", name(why)));
    }
    if out == dealt.now {
        if first_time && out == block.words && left.is_none() {
            count(at::OWN);
            note(block, || "the title's words are the card's drawings': left as written".to_owned());
        }
        return;
    }
    // The words from the far cascades' scales to the end of the offsets.
    let (from, to) = (36 + 4 * far, 52 + 4 * CASCADES);
    let place = block.address as usize + from * 4;
    let len = (to - from) * 4;
    // Still the words we know there (else the title wrote the place again:
    // left alone).
    let mut now = [0u8; READER];
    {
        let _read = crate::safecopy::step();
        crate::host::copy_mapped(now.as_mut_ptr(), place as *const u8, len, false);
    }
    let same =
        now[..len].chunks_exact(4).zip(&dealt.now[from..to]).all(|(b, w)| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) == *w);
    if !same {
        count(at::UNREAD);
        note(block, || "left: rewritten by the title".to_owned());
        dealt.gone = true;
        return;
    }
    let bytes: Vec<u8> = out[from..to].iter().flat_map(|w| w.to_le_bytes()).collect();
    crate::watch::our_write(place, len, || {
        crate::host::write_mapped(place as *mut u8, bytes.as_ptr(), len);
    });
    let before = dealt.now;
    dealt.now = out;
    if first_time {
        count(at::PATCHED);
        MOST_MOVED.fetch_max((most * 1e6) as u64, Relaxed);
    } else {
        count(at::AGAIN);
    }
    note(block, || {
        let hex = |w: &[u32]| w.iter().map(|w| format!("{w:08x}")).collect::<Vec<_>>().join(" ");
        format!(
            "changed{} (by {most:.6} of a cell at most), words {from}..{to} from [{}] to [{}]",
            if out == block.words { " back to the title's" } else { "" },
            hex(&before[from..to]),
            hex(&out[from..to])
        )
    });
}

/// The offsets' constant part, (0, 0, 0.5).
const C: [f64; 3] = [0.0, 0.0, 0.5];

/// Along the axes of a readers' view `w` (the columns of its three rows:
/// `M[a]` = (w[a], w[4 + a], w[8 + a])), `M[a] · d`.
fn dot(w: &[u32], a: usize, d: [f64; 3]) -> f64 {
    f(w[a]) * d[0] + f(w[4 + a]) * d[1] + f(w[8 + a]) * d[2]
}

/// Cascade `i`'s offset less its constant part, over its scale, along axis
/// `a` of a readers' view `w`: where its centre is from the camera.
fn from_camera(w: &[u32], i: usize, a: usize) -> f64 {
    (f(w[52 + 4 * i + a]) - C[a]) / f(w[36 + 4 * i + a])
}

/// How far, in metres, the difference of two near cells' centres may lie
/// from the one a readers' view's own offsets give for both to be its
/// frame's: the capture's frames' own agree within 9e-6 (329 views),
/// another frame's are 0.018 off at least.
const PAIRED_WITHIN: f64 = 2e-4;

/// The cascade 0 cell of the frame of the readers' view `w` among the near
/// cells seen, and whether another one, a millimetre or more from it, would
/// do as well; else why none (a count of [`at`]). Its frame's cells have
/// its axes to the bit and its cascades' scales, and (with cascade 1 drawn
/// every frame too) lie apart as the view's own offsets of cascades 0 and 1
/// say: `M (C_0 - C_1) = (o_0 - c) / s_0 - (o_1 - c) / s_1`. Frames the
/// axes do not tell apart are told apart by that.
fn paired(w: &[u32; READER_WORDS], near: &Near, far: usize) -> Result<(Cell, bool), usize> {
    let axes = axes(w);
    let mine = |c: &&Cell, i: usize| c.axes == axes && (c.across - 2.0 * f(w[36 + 4 * i])).abs() <= 4e-6 * c.across;
    let apart = |a: &Cell, b: &Cell| (0..3).any(|k| (a.centre[k] - b.centre[k]).abs() > 1e-3);
    let zeros: Vec<&Cell> = near.cells[0].iter().rev().filter(|c| mine(c, 0)).collect();
    if zeros.is_empty() {
        return Err(at::NO_NEAR);
    }
    if far < 2 {
        // Cascade 0 alone is drawn every frame: the latest of the axes.
        let first = *zeros[0];
        return Ok((first, zeros.iter().any(|c| apart(c, &first))));
    }
    let ones: Vec<&Cell> = near.cells[1].iter().rev().filter(|c| mine(c, 1)).collect();
    if ones.is_empty() {
        return Err(at::NO_NEAR);
    }
    let mut best: Option<(f64, Cell)> = None;
    let mut agreeing: Vec<Cell> = Vec::new();
    for c0 in &zeros {
        for c1 in &ones {
            let d = [c0.centre[0] - c1.centre[0], c0.centre[1] - c1.centre[1], c0.centre[2] - c1.centre[2]];
            let off = |a: usize| (dot(w, a, d) - (from_camera(w, 0, a) - from_camera(w, 1, a))).abs();
            if !(0..3).all(|a| off(a) <= PAIRED_WITHIN) {
                continue;
            }
            let most = off(0).max(off(1)).max(off(2));
            if best.is_none_or(|(least, _)| most < least) {
                best = Some((most, **c0));
            }
            agreeing.push(**c0);
        }
    }
    let Some((_, first)) = best else {
        return Err(at::NEAR_DIFFERS);
    };
    Ok((first, agreeing.iter().any(|c| apart(c, &first))))
}

/// The offset (x, y, depth) a readers' view `w` is to look the drawing `d`
/// of a far cascade up with, its frame's cascade 0 being `first`:
/// `o' = s_d (M (C_d - C_0) + (o_0 - c) / s_0) + c`.
fn looked_up(w: &[u32], first: &Cell, d: &Cell) -> [f64; 3] {
    let dc = [d.centre[0] - first.centre[0], d.centre[1] - first.centre[1], d.centre[2] - first.centre[2]];
    std::array::from_fn(|a| f(d.scale[a]) * (dot(w, a, dc) + from_camera(w, 0, a)) + C[a])
}

/// How close a drawing's scales (relative) and the offsets worked out from
/// it (in cells) are to the title's words for these to be that drawing's:
/// on the capture's drawn frames the scales are a unit in the last place
/// apart (1e-7) and the offsets 3e-7; from a frame to the next a cascade
/// moves by whole texels (1.3e-3) or not at all.
const SAME_SCALE: f64 = 1e-6;
const SAME_OFFSET: f64 = 2e-6;

/// The words of a readers' view `w` with its far cascades moved to the
/// drawings `card` holds, its frame's cascade 0 being `first`; why a far
/// cascade was left as written if one was (the last reason, a count of
/// [`at`]); the largest change of an offset, in cells. A far cascade whose
/// words are already those of the drawing on the card keeps them, to the
/// bit: the drawing is its own frame's, or the cascade has not moved since.
fn moved(w: &[u32; READER_WORDS], first: &Cell, card: &[Held; CASCADES], far: usize) -> ([u32; READER_WORDS], Option<usize>, f64) {
    let s = |i: usize, a: usize| f(w[36 + 4 * i + a]);
    let axes = axes(w);
    let mut out = *w;
    let mut left = None;
    let mut most = 0.0f64;
    for i in far..CASCADES {
        let d = match card[i] {
            Held::Nothing => {
                left = Some(at::NO_CARD);
                continue;
            }
            Held::Unseen => {
                left = Some(at::BLIND);
                continue;
            }
            Held::Drawing(d) => d,
        };
        // The cell and the view's cascade must be the same, at the scale
        // the title gives it (it changes a little with the view).
        if !((d.across / (2.0 * s(i, 0))).ln().abs() < 0.2) {
            left = Some(at::OTHER_CELL);
            continue;
        }
        // The light's axes may turn slowly (the sun moves): not too far.
        if !close(&d.axes, &axes) {
            left = Some(at::TURNED);
            continue;
        }
        let o = looked_up(w, first, &d);
        let off = |a: usize| (o[a] - f(w[52 + 4 * i + a])).abs();
        // Half a cell or more from where the title put it: a cut, not a
        // motion; left as the title wrote it.
        if (0..3).any(|a| !o[a].is_finite() || off(a) > 0.5) {
            left = Some(at::CUT);
            continue;
        }
        let off = off(0).max(off(1)).max(off(2));
        if off <= SAME_OFFSET && (0..3).all(|a| (f(d.scale[a]) / s(i, a) - 1.0).abs() <= SAME_SCALE) {
            // The title's words are this drawing's.
            continue;
        }
        out[36 + 4 * i..40 + 4 * i].copy_from_slice(&d.scale);
        for a in 0..3 {
            out[52 + 4 * i + a] = (o[a] as f32).to_bits();
        }
        most = most.max(off);
    }
    (out, left, most)
}

/// The frame line's part, whenever it is on: what was seen and changed, and
/// why not.
pub(crate) fn line(frames: f64) {
    let c: [f64; at::N] = std::array::from_fn(|i| COUNTS[i].swap(0, Relaxed) as f64 / frames.max(1.0));
    let most_moved = MOST_MOVED.swap(0, Relaxed) as f64 / 1e6;
    if crate::farshadows::at(crate::draw::frame_now).config.freeze.is_none() || frames <= 0.0 {
        return;
    }
    tracing::info!(
        "shadows: far cascades frozen with the atlas (7th), a frame: views bound of 480 bytes {:.0} (cascade draws' {:.0}, \
         with the sun's axes but not recognised {:.2}; far drawings put on the card {:.2}, unknown ones {:.2}), of 656 bytes \
         {:.0} (readers' {:.0}, new {:.2}); readers' views whose words are the card's drawings' {:.2}, changed {:.2} (by \
         {:.4} of a cell at most), changed again later {:.2}; left: no cascade 0 and 1 draws of their frame {:.2}, none \
         agreeing with their offsets {:.2}; a far cascade left: sun turned {:.2}, cut {:.2}, no drawing on the card {:.2}, \
         unknown drawing {:.2}, other cell {:.2}; rewritten by the title {:.2}; frames the sun's axes do not tell apart \
         {:.2}, views paired among them with more than one camera agreeing {:.2}",
        c[at::SEEN_480],
        c[at::CELLS],
        c[at::UNRECOGNISED],
        c[at::FAR],
        c[at::FAR_UNSEEN],
        c[at::SEEN_656],
        c[at::READERS],
        c[at::NEW],
        c[at::OWN],
        c[at::PATCHED],
        most_moved,
        c[at::AGAIN],
        c[at::NO_NEAR],
        c[at::NEAR_DIFFERS],
        c[at::TURNED],
        c[at::CUT],
        c[at::NO_CARD],
        c[at::BLIND],
        c[at::OTHER_CELL],
        c[at::UNREAD],
        c[at::SAME_AXES],
        c[at::AMBIGUOUS]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // From the capture of 11/12/2026 (`LARP_DUMP_DRAW_BYTES`): the readers'
    // view of a frame whose far cascades were drawn (`DRAWN_VIEW`, the second
    // frame of file 7478) and of the next one, which rests (`RESTING_VIEW`,
    // file 7479); the draw views of the cascades in the first (their first 52
    // words: the rest is not read), of cascades 0 and 1 in the second.
    const DRAWN_VIEW: &[&str] = &[
        "3eb3f82c be13b3a9 3f6ccd59 bd5ed5a3 bf6fa9f1 bd5dd366 3eb1d20d 40fffffd 00000000 bf7cf17b be1dc501 3d400000",
        "00000000 00000000 00000000 40800000 c197fffe 3d6f845d 3a800000 3e4ccccd 3b978e9d 3da9b457 3e800000 00000000",
        "410aa8f7 4079624f 3f9c2f01 3eccf447 45e6b6f0 45cf7932 4528eaae 44aa82a4 beac1686 40fffffe 3f800000 40400000",
        "3da68d91 3da68f42 3c0a9adb 42ec69ba 3d15c672 3d15c672 3b8a9adb 436c69ba 3c3b9a06 3c3b9a06 3b553d02 4399ab1f",
        "3b762ed8 3b762ef5 3b0a9adb 43ec69ba bf383125 bdf7aa92 3efbc7e7 00000000 bef379e4 bd767c64 3efd1d1e 3f800000",
        "beac249b bd38a6f3 3efaf8b5 40000000 bed377af bd601a73 3ef3d5ad 40400000 3900efdc 390f6167 39e4f0d8 3b8dc02e",
        "3e270a3e 3e401893 3e50cccd 3f29a667 3b449ba6 3b1374bc 3b449ba6 3b75c290 3f800000 3f800000 3f800000 3d4ccccd",
        "44400000 44400000 3aaaaaab 3aaaaaab 43c00000 43c00000 3b2aaaab 3b2aaaab 44400000 45400000 3aaaaaab 39aaaaab",
        "bf6ccd59 beb1d20d 3e1dc501 3f800000 c5050cfb c5a1d311 414bcbbb 3d23d70a 00000000 3f800000 3e800000 3eacacad",
        "3c832956 3d11daab 3de8e400 3eb178eb 3e1d89d9 3f800000 00000000 00000000 bec8b06b bc196728 3e7a588b 3e772436",
        "00000000 becdea1b bdc64902 bdc3bf45 bdc89f32 3d197453 bf7a6e08 bf77396d 00000000 00000000 bea5f6de 00000000",
        "38136e53 b8c45526 00000000 3f001dac b745aa84 b6946eaa b8d00c3f 3ef73736 3f6dc221 3eb289dd be00de8c 46361688",
        "00000000 00000000 00000000 00000000 bf80761c 3de66eb0 3ed8a1c4 3ed8a17d bef2dec5 be72d2b2 bf656b29 bf656ade",
        "3969ad42 3ffa5b3d be08e745 be08e718 3b657f32 bc34b4b4 40fe66b8 40fffffe",
    ];
    const RESTING_VIEW: &[&str] = &[
        "3eb3f49d be13b3d7 3f6cce05 bd5ed51e bf6faa9d bd5dcea9 3eb1ce8a 40fffffd 00000000 bf7cf17c be1dc4c3 3d400000",
        "00000000 00000000 00000000 40800000 c197fffe 3d6ffe16 3a800000 3e4ccccd 3b978e9d 3da9b457 3e800000 00000000",
        "410aaa60 40795138 3f9c27a1 3eccea14 45e6aa01 45cf5d3e 4528d786 44aa6ede beac15ad 40fffffe 3f800000 40400000",
        "3da68f42 3da68f42 3c0aa409 42ec5a13 3d15bc2e 3d15bb7f 3b8aa409 436c5a13 3c3b912a 3c3b90e5 3b554b22 4399a0f2",
        "3b762297 3b762279 3b0aa409 43ec5a13 bf3849e8 bdf450aa 3efbc8d5 00000000 bef3ee89 bd7f2493 3efd1cd1 3f800000",
        "bead14ae bd34aa60 3efaf773 40000000 bed20972 bd5ec1de 3ef3d2f5 40400000 3900ee8d 390f6be3 39e4fbfc 3b8dc74d",
        "3e270a3e 3e401893 3e50cccd 3f29a667 3b449ba6 3b1374bc 3b449ba6 3b75c290 3f800000 3f800000 3f800000 3d4ccccd",
        "44400000 44400000 3aaaaaab 3aaaaaab 43c00000 43c00000 3b2aaaab 3b2aaaab 44400000 45400000 3aaaaaab 39aaaaab",
        "bf6cce05 beb1ce8a 3e1dc4c3 3f800000 c5050cfb c5a1d311 414bcbbb 3d23d70a 00000000 3f800000 3e800000 3d888889",
        "3c832800 3d11e4ab 3de8ef00 3eb181c0 3e1d89d9 3f800000 00000000 00000000 bec8b06b bc196728 3e7a588b 3e772436",
        "00000000 becdea1b bdc64902 bdc3bf45 bdc89f32 3d197453 bf7a6e08 bf77396d 00000000 00000000 bea5f6de 00000000",
        "38136b68 b8c455b3 00000000 3f002c39 b7459775 b6945d02 b8d00c94 3ef735c4 3f6dc32d 3eb2869e be00d1c5 46362887",
        "00000000 00000000 00000000 00000000 bf80602e 3de83cee 3ed89ba2 3ed89b5b bef2edfb be74f23b bf6569c4 bf656979",
        "38fb9c23 3ffa30a0 be09337c be09334f 3be57e7b 3b6ab71e 40fe66b9 40ffffff",
    ];
    const DRAWN_CELL0: &[&str] = &[
        "3eb3f82c 3e13b3a9 bf6ccd59 00000000 bf6fa9f1 3d5dd366 beb1d20d 00000000 00000000 3f7cf17b 3e1dc501 00000000",
        "00000000 00000000 00000000 3f800000 3e268d91 00000000 00000000 00000000 00000000 3e268f42 00000000 00000000",
        "00000000 00000000 bc0a9adb 00000000 80000000 80000000 3f000000 3f800000 3eb3f82c bf6fa9f1 00000000 00000000",
        "3e13b3a9 3d5dd366 3f7cf17b 00000000 bf6ccd59 beb1d20d 3e1dc501 00000000 00000000 00000000 00000000 3f800000",
        "450ce61d 459812a9 c1d11a50 3f800000",
    ];
    // Cascade 3's draw view in the drawn frame (the same capture, file 7478).
    const DRAWN_CELL3: &[&str] = &[
        "3eb3f82c 3e13b3a9 bf6ccd59 00000000 bf6fa9f1 3d5dd366 beb1d20d 00000000 00000000 3f7cf17b 3e1dc501 00000000",
        "00000000 00000000 00000000 3f800000 3bf62ed8 00000000 00000000 00000000 00000000 3bf62ef5 00000000 00000000",
        "00000000 00000000 bb0a9adb 00000000 80000000 80000000 3f000000 3f800000 3eb3f82c bf6fa9f1 00000000 00000000",
        "3e13b3a9 3d5dd366 3f7cf17b 00000000 bf6ccd59 beb1d20d 3e1dc501 00000000 00000000 00000000 00000000 3f800000",
        "450a33d5 459af107 c13a298c 3f800000",
    ];
    const DRAWN_CELL2: &[&str] = &[
        "3eb3f82c 3e13b3a9 bf6ccd59 00000000 bf6fa9f1 3d5dd366 beb1d20d 00000000 00000000 3f7cf17b 3e1dc501 00000000",
        "00000000 00000000 00000000 3f800000 3cbb9a06 00000000 00000000 00000000 00000000 3cbb9a06 00000000 00000000",
        "00000000 00000000 bb553d02 00000000 80000000 80000000 3f000000 3f800000 3eb3f82c bf6fa9f1 00000000 00000000",
        "3e13b3a9 3d5dd366 3f7cf17b 00000000 bf6ccd59 beb1d20d 3e1dc501 00000000 00000000 00000000 00000000 3f800000",
        "450c5a21 4598a7b2 c1bb373c 3f800000",
    ];
    const RESTING_CELL0: &[&str] = &[
        "3eb3f49d 3e13b3d7 bf6cce05 00000000 bf6faa9d 3d5dcea9 beb1ce8a 00000000 00000000 3f7cf17c 3e1dc4c3 00000000",
        "00000000 00000000 00000000 3f800000 3e268f42 00000000 00000000 00000000 00000000 3e268f42 00000000 00000000",
        "00000000 00000000 bc0aa409 00000000 80000000 80000000 3f000000 3f800000 3eb3f49d bf6faa9d 00000000 00000000",
        "3e13b3d7 3d5dcea9 3f7cf17c 00000000 bf6cce05 beb1ce8a 3e1dc4c3 00000000 00000000 00000000 00000000 3f800000",
        "450cd795 459821fe c1d05d2d 3f800000",
    ];

    // The same capture, files 6446 (`_A`: drawn), 6447 (`_B`) and 6448 (`_C`:
    // both rest), and 7481 (`_D`: drawn): a readers' view of each and its
    // cascades' draws' views. Word 30 of a draw's view is `3effffff`, not
    // 0.5, in `CELL0_A`, `CELL1_A`, `CELL3_A`, `CELL0_B`, `CELL1_B` and
    // `CELL2_D`.
    const VIEW_A: &[&str] = &[
        "3ebbc2cb be195d1b 3f6b0ef0 bd80e36d bf6e2a2f bd71d036 3eb94fda 40fffffc 00000000 bf7ca935 be24d936 3d400000",
        "00000000 00000000 00000000 40800000 c197fffe 3d909f43 3a800000 3e4ccccd 3b978e9d 3da9b457 3e800000 00000000",
        "41c64fd6 40dbb0d6 3fd1e209 3ef3eb62 46a17aac 4632e32c 455e2be9 44c69db7 bee4cba6 40fffffd 3f800000 40400000",
        "3e6e3456 3e6e3456 3c0d9d0b 42e763f4 3d83f126 3d83f016 3b8d9d0b 436763f4 3c7c1a6b 3c7c1a6b 3b59ddeb 4396675e",
        "3b927e47 3b927e47 3b0d9d0b 43e763f4 bf46b031 be1ca172 3ef426fa 00000000 bed3b4b1 bdd87d06 3ef6f0ae 3f800000",
        "be819991 bd87db86 3eee2fdb 40000000 bea86014 bdabf71f 3ecb8ce6 40400000 38344e50 38a2c3ca 39aa5d8d 3b6e3689",
        "3e270a3e 3e401893 3e50cccd 3f29a667 3b449ba6 3b1374bc 3b449ba6 3b75c290 3f800000 3f800000 3f800000 3d4ccccd",
        "44400000 44400000 3aaaaaab 3aaaaaab 43c00000 43c00000 3b2aaaab 3b2aaaab 44400000 45400000 3aaaaaab 39aaaaab",
        "bf6b0ef0 beb94fda 3e24d936 3f800000 c510e2a3 c5ade9f0 4154341b 3d1d89d9 00000000 3f800000 3e800000 3f800000",
        "3bb76aab 3ca59156 3dad4e00 3e951f2b 3e1d89d9 3f800000 00000000 00000000 becedbc9 b902ea62 3bafa59b 3baf944f",
        "00000000 bece84b2 bd6beb6e bd6bd433 bb0e1cf6 3cbe8f39 bf7fab84 bf7f9257 00000000 00000000 bc23e72e 00000000",
        "3819d052 b8c31ac6 00000000 3efd780d b77425f3 b6c07a63 b8cf2239 3f009ac5 3f6b3ba8 3eb9731b be202ced 4607e31b",
        "00000000 00000000 00000000 00000000 bf405135 3ef88a7c 3f4147b0 3f414771 bf75adcb bec28bf3 bf174a78 bf174a46",
        "3725a484 4004ef83 be9178e8 be9178b8 b9925a73 3beab8a0 40fe66b8 40fffffe",
    ];
    const CELL0_A: &[&str] = &[
        "3ebbc2cb 3e195d1b bf6b0ef0 00000000 bf6e2a2f 3d71d036 beb94fda 00000000 00000000 3f7ca935 3e24d936 00000000",
        "00000000 00000000 00000000 3f800000 3eee3457 00000000 00000000 00000000 00000000 3eee3457 00000000 00000000",
        "00000000 00000000 bc0d9d0b 00000000 80000000 80000000 3effffff 3f800000 3ebbc2cb bf6e2a2f 00000000 00000000",
        "3e195d1b 3d71d036 3f7ca935 00000000 bf6b0ef0 beb94fda 3e24d936 00000000 00000000 00000000 00000000 3f800000",
        "450f4d2d 45ada6f2 c04af698 3f800000",
    ];
    const CELL1_A: &[&str] = &[
        "3ebbc2cb 3e195d1b bf6b0ef0 00000000 bf6e2a2f 3d71d036 beb94fda 00000000 00000000 3f7ca935 3e24d936 00000000",
        "00000000 00000000 00000000 3f800000 3e03f126 00000000 00000000 00000000 00000000 3e03f016 00000000 00000000",
        "00000000 00000000 bb8d9d0b 00000000 80000000 80000000 3effffff 3f800000 3ebbc2cb bf6e2a2f 00000000 00000000",
        "3e195d1b 3d71d036 3f7ca935 00000000 bf6b0ef0 beb94fda 3e24d936 00000000 00000000 00000000 00000000 3f800000",
        "450f28a1 45adba3e bffc80d3 3f800000",
    ];
    const CELL2_A: &[&str] = &[
        "3ebbc2cb 3e195d1b bf6b0ef0 00000000 bf6e2a2f 3d71d036 beb94fda 00000000 00000000 3f7ca935 3e24d936 00000000",
        "00000000 00000000 00000000 3f800000 3cfc1a6b 00000000 00000000 00000000 00000000 3cfc1a6b 00000000 00000000",
        "00000000 00000000 bb59ddeb 00000000 80000000 80000000 3f000000 3f800000 3ebbc2cb bf6e2a2f 00000000 00000000",
        "3e195d1b 3d71d036 3f7ca935 00000000 bf6b0ef0 beb94fda 3e24d936 00000000 00000000 00000000 00000000 3f800000",
        "450e9691 45adf3b9 3fd81f47 3f800000",
    ];
    const CELL3_A: &[&str] = &[
        "3ebbc2cb 3e195d1b bf6b0ef0 00000000 bf6e2a2f 3d71d036 beb94fda 00000000 00000000 3f7ca935 3e24d936 00000000",
        "00000000 00000000 00000000 3f800000 3c127e48 00000000 00000000 00000000 00000000 3c127e48 00000000 00000000",
        "00000000 00000000 bb0d9d0b 00000000 80000000 80000000 3effffff 3f800000 3ebbc2cb bf6e2a2f 00000000 00000000",
        "3e195d1b 3d71d036 3f7ca935 00000000 bf6b0ef0 beb94fda 3e24d936 00000000 00000000 00000000 00000000 3f800000",
        "450b4b6e 45af38a3 41af577d 3f800000",
    ];
    const VIEW_B: &[&str] = &[
        "3ebbbf25 be1950f0 3f6b102b bd80e371 bf6e2ae6 bd71b798 3eb94ca9 40fffffe 00000000 bf7ca9c0 be24cba5 3d400000",
        "00000000 00000000 00000000 40800000 c197fffe 3d90741b 3a800000 3e4ccccd 3b978e9d 3da9b457 3e800000 00000000",
        "41c547f5 40dbb0d6 3fd1e209 3ef3eb62 46a0a3cc 4632e329 455e2be5 44c69db3 bee4cbad 40fffffe 3f800000 40400000",
        "3e6cf761 3e6cf761 3c0d9d0e 42e763ef 3d83f126 3d83f016 3b8d9d0e 436763ef 3c7c1a6b 3c7c1a6b 3b59ddef 4396675b",
        "3b927e47 3b927e47 3b0d9d0e 43e763ef bf2973bf be08f300 3ef1aa68 00000000 bebb209c bdbba284 3ef4959b 3f800000",
        "be6326fd bd76cf22 3ee98dc0 40000000 be94ec80 bd962238 3ebde828 40400000 38353f7d 38a2c3ca 39aa5d8d 3b6e3689",
        "3e270a3e 3e401893 3e50cccd 3f29a667 3b449ba6 3b1374bc 3b449ba6 3b75c290 3f800000 3f800000 3f800000 3d4ccccd",
        "44400000 44400000 3aaaaaab 3aaaaaab 43c00000 43c00000 3b2aaaab 3b2aaaab 44400000 45400000 3aaaaaab 39aaaaab",
        "bf6b102b beb94ca9 3e24cba5 3f800000 c510e2a3 c5ade9f0 4154341b 3d1d89d9 00000000 3f800000 3e800000 3f800000",
        "3bb86000 3ca59156 3dad4e00 3e951f2b 3e1d89d9 3f800000 00000000 00000000 becedbc9 b902ea62 3bafa59b 3baf944f",
        "00000000 bece84b2 bd6beb6e bd6bd433 bb0e1cf6 3cbe8f39 bf7fab84 bf7f9257 00000000 00000000 bc23e72e 00000000",
        "3819cd55 b8c31b5c 00000000 3efd7e28 b77411fb b6c06655 b8cf22aa 3f009995 3f6b3cde 3eb96fe7 be201f58 4607f14d",
        "00000000 00000000 00000000 00000000 bf11ce25 3f0b3818 3f58f5df 3f58f598 bf89eadc be934b59 bee58b7e bee58b33",
        "b8f027c1 4004f57e be917e63 be917e33 3b533a6e bb7d66bd 40fe66b8 40fffffe",
    ];
    const CELL0_B: &[&str] = &[
        "3ebbbf25 3e1950f0 bf6b102b 00000000 bf6e2ae6 3d71b798 beb94ca9 00000000 00000000 3f7ca9c0 3e24cba5 00000000",
        "00000000 00000000 00000000 3f800000 3eecf761 00000000 00000000 00000000 00000000 3eecf761 00000000 00000000",
        "00000000 00000000 bc0d9d0e 00000000 80000000 80000000 3effffff 3f800000 3ebbbf25 bf6e2ae6 00000000 00000000",
        "3e1950f0 3d71b798 3f7ca9c0 00000000 bf6b102b beb94ca9 3e24cba5 00000000 00000000 00000000 00000000 3f800000",
        "450f4ad4 45ada552 c04a3895 3f800000",
    ];
    const CELL1_B: &[&str] = &[
        "3ebbbf25 3e1950f0 bf6b102b 00000000 bf6e2ae6 3d71b798 beb94ca9 00000000 00000000 3f7ca9c0 3e24cba5 00000000",
        "00000000 00000000 00000000 3f800000 3e03f126 00000000 00000000 00000000 00000000 3e03f016 00000000 00000000",
        "00000000 00000000 bb8d9d0e 00000000 80000000 80000000 3effffff 3f800000 3ebbbf25 bf6e2ae6 00000000 00000000",
        "3e1950f0 3d71b798 3f7ca9c0 00000000 bf6b102b beb94ca9 3e24cba5 00000000 00000000 00000000 00000000 3f800000",
        "450f2024 45adb518 c0011ea5 3f800000",
    ];
    const VIEW_C: &[&str] = &[
        "3ebbbf21 be195116 3f6b1029 bd80e373 bf6e2ae6 bd71b7d0 3eb94ca4 40fffffd 00000000 bf7ca9c0 be24cbcc 3d400000",
        "00000000 00000000 00000000 40800000 c197fffe 3d90594d 3a800000 3e4ccccd 3b978e9d 3da9b457 3e800000 00000000",
        "41c442ce 40dbb0d6 3fd1e209 3ef3eb62 469fcf23 4632e325 455e2bdf 44c69dae bee4cbb1 40fffffd 3f800000 40400000",
        "3e6bbdb2 3e6bbdb2 3c0d9d11 42e763ea 3d83f126 3d83f016 3b8d9d11 436763ea 3c7c1a6b 3c7c1a6b 3b59ddf4 43966758",
        "3b927e47 3b927e47 3b0d9d11 43e763ea bf067ead bde40aee 3eef96d2 00000000 be9b5aa9 bdaa8078 3ef290fb 3f800000",
        "be3ce428 bd5e62af 3ee59636 40000000 be7806f0 bd8b04a7 3eb239ba 40400000 383630a9 38a2c3ca 39aa5d8d 3b6e3689",
        "3e270a3e 3e401893 3e50cccd 3f29a667 3b449ba6 3b1374bc 3b449ba6 3b75c290 3f800000 3f800000 3f800000 3d4ccccd",
        "44400000 44400000 3aaaaaab 3aaaaaab 43c00000 43c00000 3b2aaaab 3b2aaaab 44400000 45400000 3aaaaaab 39aaaaab",
        "bf6b1029 beb94ca4 3e24cbcc 3f800000 c510e2a3 c5ade9f0 4154341b 3d1d89d9 00000000 3f800000 3e800000 3f800000",
        "3bb95556 3ca59156 3dad4e00 3e951f2b 3e1d89d9 3f800000 00000000 00000000 becedbc9 b902ea62 3bafa59b 3baf944f",
        "00000000 bece84b2 bd6beb6e bd6bd433 bb0e1cf6 3cbe8f39 bf7fab84 bf7f9257 00000000 00000000 bc23e72e 00000000",
        "3819cd51 b8c31b5d 00000000 3efd835f b774123d b6c06684 b8cf22a9 3f0099ea 3f6b3cdd 3eb96fe1 be201f82 4607eff8",
        "00000000 00000000 00000000 00000000 bebdb18d 3f1601f5 3f69d752 3f69d705 bf949df9 be3fe7f9 be9593c8 be959397",
        "b979e840 4004f59b be911311 be9112e1 3bdc5c1f 3c300a06 40fe66b8 40fffffe",
    ];
    const CELL0_C: &[&str] = &[
        "3ebbbf21 3e195116 bf6b1029 00000000 bf6e2ae6 3d71b7d0 beb94ca4 00000000 00000000 3f7ca9c0 3e24cbcc 00000000",
        "00000000 00000000 00000000 3f800000 3eebbdb3 00000000 00000000 00000000 00000000 3eebbdb3 00000000 00000000",
        "00000000 00000000 bc0d9d12 00000000 80000000 80000000 3f000000 3f800000 3ebbbf21 bf6e2ae6 00000000 00000000",
        "3e195116 3d71b7d0 3f7ca9c0 00000000 bf6b1029 beb94ca4 3e24cbcc 00000000 00000000 00000000 00000000 3f800000",
        "450f4917 45ada36c c04b3185 3f800000",
    ];
    const CELL1_C: &[&str] = &[
        "3ebbbf21 3e195116 bf6b1029 00000000 bf6e2ae6 3d71b7d0 beb94ca4 00000000 00000000 3f7ca9c0 3e24cbcc 00000000",
        "00000000 00000000 00000000 3f800000 3e03f126 00000000 00000000 00000000 00000000 3e03f016 00000000 00000000",
        "00000000 00000000 bb8d9d12 00000000 80000000 80000000 3f000000 3f800000 3ebbbf21 bf6e2ae6 00000000 00000000",
        "3e195116 3d71b7d0 3f7ca9c0 00000000 bf6b1029 beb94ca4 3e24cbcc 00000000 00000000 00000000 00000000 3f800000",
        "450f1a12 45adaf08 bfff8f6b 3f800000",
    ];
    const DRAWN_CELL1: &[&str] = &[
        "3eb3f82c 3e13b3a9 bf6ccd59 00000000 bf6fa9f1 3d5dd366 beb1d20d 00000000 00000000 3f7cf17b 3e1dc501 00000000",
        "00000000 00000000 00000000 3f800000 3d95c672 00000000 00000000 00000000 00000000 3d95c672 00000000 00000000",
        "00000000 00000000 bb8a9adb 00000000 80000000 80000000 3f000000 3f800000 3eb3f82c bf6fa9f1 00000000 00000000",
        "3e13b3a9 3d5dd366 3f7cf17b 00000000 bf6ccd59 beb1d20d 3e1dc501 00000000 00000000 00000000 00000000 3f800000",
        "450cc9ca 459830df c1cf67e7 3f800000",
    ];
    const RESTING_CELL1: &[&str] = &[
        "3eb3f49d 3e13b3d7 bf6cce05 00000000 bf6faa9d 3d5dcea9 beb1ce8a 00000000 00000000 3f7cf17c 3e1dc4c3 00000000",
        "00000000 00000000 00000000 3f800000 3d95bc2e 00000000 00000000 00000000 00000000 3d95bb7f 00000000 00000000",
        "00000000 00000000 bb8aa409 00000000 80000000 80000000 3f000000 3f800000 3eb3f49d bf6faa9d 00000000 00000000",
        "3e13b3d7 3d5dcea9 3f7cf17c 00000000 bf6cce05 beb1ce8a 3e1dc4c3 00000000 00000000 00000000 00000000 3f800000",
        "450cbb4a 45984069 c1ce0bb3 3f800000",
    ];
    const VIEW_D: &[&str] = &[
        "3eb3f116 be13b404 3f6cceae bd5ed42f bf6fab44 bd5dc9f9 3eb1cb11 40fffffe 00000000 bf7cf17f be1dc483 3d400000",
        "00000000 00000000 00000000 40800000 c197fffe 3d70035d 3a800000 3e4ccccd 3b978e9d 3da9b457 3e800000 00000000",
        "410aaa60 40793279 3f9c1a73 3eccd6bf 45e68d21 45cf29b9 4528b425 44aa4976 beac14e2 40fffffe 3f800000 40400000",
        "3da68f42 3da68f42 3c0ab566 42ec3c7d 3d15a9b7 3d15a9b7 3b8ab566 436c3c7d 3c3b8155 3c3b8155 3b5565d8 43998db7",
        "3b760b5f 3b760b5f 3b0ab566 43ec3c7d bf37beba bdf66959 3efbcc1f 00000000 bef44063 bd797bf4 3efd1d34 3f800000",
        "beac1ad5 bd2c2f9f 3efaf6be 40000000 bed1c898 bd5be823 3ef3d0ec 40400000 3900ee8d 390f7ced 39e50efd 3b8dd49d",
        "3e270a3e 3e401893 3e50cccd 3f29a667 3b449ba6 3b1374bc 3b449ba6 3b75c290 3f800000 3f800000 3f800000 3d4ccccd",
        "44400000 44400000 3aaaaaab 3aaaaaab 43c00000 43c00000 3b2aaaab 3b2aaaab 44400000 45400000 3aaaaaab 39aaaaab",
        "bf6cceae beb1cb11 3e1dc483 3f800000 c5050cfb c5a1d311 414bcbbb 3d23d70a 00000000 3f800000 3e800000 3f6eeef0",
        "3c832800 3d11f6ab 3de902ab 3eb19280 3e1d89d9 3f800000 00000000 00000000 bec8b06b bc196728 3e7a588b 3e772436",
        "00000000 becdea1b bdc64902 bdc3bf45 bdc89f32 3d197453 bf7a6e08 bf77396d 00000000 00000000 bea5f6de 00000000",
        "38136885 b8c4563d 00000000 3f0048d0 b7458542 b6944c05 b8d00ce6 3ef735bf 3f6dc431 3eb28364 be00c58b 4636359a",
        "00000000 00000000 00000000 00000000 bf804fce 3de69555 3ed89389 3ed89342 bef236ac be75b2fc bf656b0b bf656ac0",
        "b9ad6663 3ff9f189 be094447 be09441a b991f4c9 3beab8ed 40fe66b6 40fffffc",
    ];
    const CELL0_D: &[&str] = &[
        "3eb3f116 3e13b404 bf6cceae 00000000 bf6fab44 3d5dc9f9 beb1cb11 00000000 00000000 3f7cf17f 3e1dc483 00000000",
        "00000000 00000000 00000000 3f800000 3e268f42 00000000 00000000 00000000 00000000 3e268f42 00000000 00000000",
        "00000000 00000000 bc0ab566 00000000 80000000 80000000 3f000000 3f800000 3eb3f116 bf6fab44 00000000 00000000",
        "3e13b404 3d5dc9f9 3f7cf17f 00000000 bf6cceae beb1cb11 3e1dc483 00000000 00000000 00000000 00000000 3f800000",
        "450cba9d 459840ac c1ce5ff8 3f800000",
    ];
    const CELL1_D: &[&str] = &[
        "3eb3f116 3e13b404 bf6cceae 00000000 bf6fab44 3d5dc9f9 beb1cb11 00000000 00000000 3f7cf17f 3e1dc483 00000000",
        "00000000 00000000 00000000 3f800000 3d95a9b7 00000000 00000000 00000000 00000000 3d95a9b7 00000000 00000000",
        "00000000 00000000 bb8ab566 00000000 80000000 80000000 3f000000 3f800000 3eb3f116 bf6fab44 00000000 00000000",
        "3e13b404 3d5dc9f9 3f7cf17f 00000000 bf6cceae beb1cb11 3e1dc483 00000000 00000000 00000000 00000000 3f800000",
        "450c9de6 45985f6f c1cc7237 3f800000",
    ];
    const CELL2_D: &[&str] = &[
        "3eb3f116 3e13b404 bf6cceae 00000000 bf6fab44 3d5dc9f9 beb1cb11 00000000 00000000 3f7cf17f 3e1dc483 00000000",
        "00000000 00000000 00000000 3f800000 3cbb8155 00000000 00000000 00000000 00000000 3cbb8155 00000000 00000000",
        "00000000 00000000 bb5565d8 00000000 80000000 80000000 3effffff 3f800000 3eb3f116 bf6fab44 00000000 00000000",
        "3e13b404 3d5dc9f9 3f7cf17f 00000000 bf6cceae beb1cb11 3e1dc483 00000000 00000000 00000000 00000000 3f800000",
        "450c2dc8 4598d5cf c1ba8182 3f800000",
    ];
    const CELL3_D: &[&str] = &[
        "3eb3f116 3e13b404 bf6cceae 00000000 bf6fab44 3d5dc9f9 beb1cb11 00000000 00000000 3f7cf17f 3e1dc483 00000000",
        "00000000 00000000 00000000 3f800000 3bf60b60 00000000 00000000 00000000 00000000 3bf60b60 00000000 00000000",
        "00000000 00000000 bb0ab566 00000000 80000000 80000000 3f000000 3f800000 3eb3f116 bf6fab44 00000000 00000000",
        "3e13b404 3d5dc9f9 3f7cf17f 00000000 bf6cceae beb1cb11 3e1dc483 00000000 00000000 00000000 00000000 3f800000",
        "450a0c15 459b18fa c138bd38 3f800000",
    ];

    fn words(lines: &[&str], len: usize) -> Vec<u32> {
        let mut w: Vec<u32> =
            lines.iter().flat_map(|l| l.split_whitespace()).map(|h| u32::from_str_radix(h, 16).unwrap()).collect();
        w.resize(len, 0);
        w
    }

    fn view(lines: &[&str]) -> [u32; READER_WORDS] {
        words(lines, READER_WORDS).try_into().unwrap()
    }

    fn the_cell(lines: &[&str]) -> Cell {
        cell(&words(lines, WRITER / 4)).expect("a cell's view")
    }

    fn drawing(lines: &[&str]) -> Held {
        Held::Drawing(the_cell(lines))
    }

    /// The near cells seen, in this order.
    fn near_of(cells: &[(usize, Cell)]) -> Near {
        let mut near = Near { cells: [Vec::new(), Vec::new()], changes: 0 };
        for &(i, c) in cells {
            note_near(&mut near, i, c);
        }
        near
    }

    /// The three drawn frames of the capture: 7478's second, 6446 (cells 0,
    /// 1 and 3 with the rounded 0.5) and 7481 (cell 2 with it).
    const DRAWN_FRAMES: [(&[&str], [&[&str]; 4]); 3] = [
        (DRAWN_VIEW, [DRAWN_CELL0, DRAWN_CELL1, DRAWN_CELL2, DRAWN_CELL3]),
        (VIEW_A, [CELL0_A, CELL1_A, CELL2_A, CELL3_A]),
        (VIEW_D, [CELL0_D, CELL1_D, CELL2_D, CELL3_D]),
    ];

    #[test]
    fn views_recognised() {
        let view = view(DRAWN_VIEW);
        assert!(is_reader(&view));
        assert!(!is_reader(&[0u32; READER_WORDS]));
        let c2 = the_cell(DRAWN_CELL2);
        assert!((c2.across - 2.0 * f(view[36 + 8])).abs() <= 4e-6 * c2.across);
        assert!(cell(&view[..WRITER / 4]).is_none());
    }

    /// 7th version: the 0.5 of a draw's view (word 30) is the title's
    /// product and comes out one unit in the last place below it in six of
    /// the capture's 38 cells' views; the 6th asked for 0.5 to the bit and
    /// did not see these draws (a far one: its drawing never on the card; a
    /// cascade 0: its frame's views left as written).
    #[test]
    fn a_draws_view_with_its_half_rounded_is_recognised() {
        for lines in [CELL0_A, CELL1_A, CELL3_A, CELL0_B, CELL1_B, CELL2_D] {
            let w = words(lines, WRITER / 4);
            assert_eq!(w[30], 0x3eff_ffff);
            assert!(cell(&w).is_some());
        }
        assert_eq!(words(CELL2_A, WRITER / 4)[30], 0.5f32.to_bits());
        // Not anything near 0.5.
        let mut w = words(CELL0_A, WRITER / 4);
        w[30] = 0.4999f32.to_bits();
        assert!(cell(&w).is_none());
        w[30] = 0;
        assert!(cell(&w).is_none());
    }

    /// A draw's view gives the readers' scale words of its cascade (x and y
    /// halved, depth negated, and 1 / depth), to a unit in the last place.
    #[test]
    fn cells_give_the_readers_scales() {
        for (lines, cells) in DRAWN_FRAMES {
            let view = view(lines);
            for (i, lines) in cells.into_iter().enumerate() {
                let c = the_cell(lines);
                for k in 0..4 {
                    assert!(c.scale[k].abs_diff(view[36 + 4 * i + k]) <= 1, "cascade {i}, word {k}");
                }
            }
        }
    }

    /// In the frames drawn, the offsets worked out from the centres are the
    /// title's own.
    #[test]
    fn drawn_frame_gives_the_titles_offsets() {
        for (lines, cells) in DRAWN_FRAMES {
            let view = view(lines);
            let c0 = the_cell(cells[0]);
            for i in 1..CASCADES {
                let o = looked_up(&view, &c0, &the_cell(cells[i]));
                for a in 0..3 {
                    assert!((o[a] - f(view[52 + 4 * i + a])).abs() < 5e-7, "cascade {i}, axis {a}");
                }
            }
        }
    }

    /// A view whose frame's own far drawings are on the card keeps the
    /// title's words, to the bit: they are the ones worked out from the
    /// drawings (not: the drawings have the view's axes, the 6th's test).
    #[test]
    fn own_frame_keeps_the_titles_words() {
        for (lines, cells) in DRAWN_FRAMES {
            let view = view(lines);
            let card = [Held::Nothing, Held::Nothing, drawing(cells[2]), drawing(cells[3])];
            let (out, left, most) = moved(&view, &the_cell(cells[0]), &card, 2);
            assert_eq!(out, view);
            assert_eq!(left, None);
            assert_eq!(most, 0.0);
        }
    }

    /// Cascades 2 and 3 of `p` are at these offsets, with the scales of
    /// the drawing of `c2` and `c3`, and every other word is `view`'s.
    fn follows(p: &[u32; READER_WORDS], view: &[u32; READER_WORDS], (c2, c3): (Cell, Cell), want: [[f64; 3]; 2]) {
        assert_eq!(p[..44], view[..44]);
        assert_eq!(p[52..60], view[52..60]);
        assert_eq!(p[68..], view[68..]);
        assert_eq!(p[44..48], c2.scale);
        assert_eq!(p[48..52], c3.scale);
        for (i, want) in want.into_iter().enumerate() {
            for a in 0..3 {
                let got = f(p[60 + 4 * i + a]);
                assert!((got - want[a]).abs() < 2e-6, "cascade {}, axis {a}: {got}", 2 + i);
            }
            assert_eq!(p[63 + 4 * i], view[63 + 4 * i]);
        }
    }

    /// In the next frame, which rests, cascades 2 and 3 are looked up where
    /// they were drawn, moved by the camera's motion (worked out apart from
    /// the capture: cascade 2 -0.312066, -0.044116, 0.490795; the title's
    /// offsets for that frame are -0.338048, -0.044108, 0.490169), with the
    /// drawing's scales.
    #[test]
    fn resting_frame_follows_the_drawing() {
        let view = view(RESTING_VIEW);
        let (c2, c3) = (the_cell(DRAWN_CELL2), the_cell(DRAWN_CELL3));
        let card = [Held::Nothing, Held::Nothing, Held::Drawing(c2), Held::Drawing(c3)];
        let (p, left, most) = moved(&view, &the_cell(RESTING_CELL0), &card, 2);
        assert_eq!(left, None);
        follows(&p, &view, (c2, c3), [[-0.312066, -0.044116, 0.490795], [-0.405099, -0.054395, 0.476635]]);
        assert!(most > 0.02);
    }

    /// 7th version, frames the sun's axes do not tell apart (0.6 a frame
    /// at a standstill in play): the same resting frame and the same
    /// drawing, the drawing's cells under the view's own axes. The 6th took
    /// such a drawing for the view's own frame's and left the view as
    /// written; it is moved as above.
    #[test]
    fn a_drawing_with_the_views_axes_is_not_taken_for_its_frames() {
        let view = view(RESTING_VIEW);
        let same = super::axes(&view);
        let (c2, c3) = (Cell { axes: same, ..the_cell(DRAWN_CELL2) }, Cell { axes: same, ..the_cell(DRAWN_CELL3) });
        let card = [Held::Nothing, Held::Nothing, Held::Drawing(c2), Held::Drawing(c3)];
        let (p, left, _) = moved(&view, &the_cell(RESTING_CELL0), &card, 2);
        assert_eq!(left, None);
        assert_ne!(p, view);
        follows(&p, &view, (c2, c3), [[-0.312066, -0.044116, 0.490795], [-0.405099, -0.054395, 0.476635]]);
    }

    /// A view is paired with its own frame's cascade 0, whichever order the
    /// frames' cells were seen in (lists of two frames are translated at
    /// once).
    #[test]
    fn a_view_is_paired_with_its_frames_cascade_0() {
        let seen = [(0, DRAWN_CELL0), (1, DRAWN_CELL1), (0, RESTING_CELL0), (1, RESTING_CELL1)].map(|(i, l)| (i, the_cell(l)));
        let mut back = seen;
        back.reverse();
        for near in [near_of(&seen), near_of(&back)] {
            assert_eq!(paired(&view(DRAWN_VIEW), &near, 2), Ok((the_cell(DRAWN_CELL0), false)));
            assert_eq!(paired(&view(RESTING_VIEW), &near, 2), Ok((the_cell(RESTING_CELL0), false)));
        }
    }

    /// 7th version, frames the sun's axes do not tell apart: two frames'
    /// near cells with the same axes and the same scales (the capture's
    /// frames 6447 and 6448: 6448's centres, put under 6447's axes and
    /// scales). The 6th kept one frame for the axes, the last seen, and
    /// gave its cascade 0 to both frames' views; a view takes the cells
    /// that lie apart as its own offsets say, whichever came last.
    #[test]
    fn frames_with_the_same_axes_are_told_apart_by_the_offsets() {
        let (b0, b1) = (the_cell(CELL0_B), the_cell(CELL1_B));
        let (c0, c1) = (Cell { centre: the_cell(CELL0_C).centre, ..b0 }, Cell { centre: the_cell(CELL1_C).centre, ..b1 });
        let view = view(VIEW_B);
        for near in [near_of(&[(0, b0), (1, b1), (0, c0), (1, c1)]), near_of(&[(0, c0), (1, c1), (0, b0), (1, b1)])] {
            assert_eq!(paired(&view, &near, 2), Ok((b0, false)));
        }
        // The other frame's alone: not this view's (the 6th took them).
        assert_eq!(paired(&view, &near_of(&[(0, c0), (1, c1)]), 2), Err(at::NEAR_DIFFERS));
        // Two frames whose cascades 0 and 1 moved together are not told
        // apart: said (counted in the line).
        let by = |c: Cell| Cell { centre: [c.centre[0] + 0.002, c.centre[1], c.centre[2]], ..c };
        let (first, more) = paired(&view, &near_of(&[(0, b0), (1, b1), (0, by(b0)), (1, by(b1))]), 2).unwrap();
        assert!(more);
        assert!(first == b0 || first == by(b0));
    }

    /// A view whose frame's near cells are not seen yet waits for them.
    #[test]
    fn a_view_waits_for_its_frames_near_cells() {
        let view = view(RESTING_VIEW);
        assert_eq!(paired(&view, &near_of(&[]), 2), Err(at::NO_NEAR));
        assert_eq!(paired(&view, &near_of(&[(0, the_cell(RESTING_CELL0))]), 2), Err(at::NO_NEAR));
        // Another frame's cells (other axes, other scales).
        assert_eq!(paired(&view, &near_of(&[(0, the_cell(DRAWN_CELL0)), (1, the_cell(DRAWN_CELL1))]), 2), Err(at::NO_NEAR));
        // With cascade 0 alone drawn every frame: the latest of its axes.
        let near = near_of(&[(0, the_cell(DRAWN_CELL0)), (0, the_cell(RESTING_CELL0))]);
        assert_eq!(paired(&view, &near, 1), Ok((the_cell(RESTING_CELL0), false)));
    }

    /// 7th version, the frames that flickered: the capture's 6446 (drawn;
    /// the views of its cells 0, 1 and 3 have the rounded 0.5), 6447 and
    /// 6448 (resting; 6447's cells 0 and 1 have it). The 6th saw neither
    /// 6446's cascade 3 (so the card kept the drawing before) nor 6447's
    /// cascade 0 (so its views stayed as the title wrote them: 20 and 28
    /// texels and the depth off what the atlas held). All seen, each
    /// frame's views follow 6446's drawing (offsets worked out apart from
    /// the capture).
    #[test]
    fn frames_whose_draws_views_are_rounded_follow_the_drawing() {
        let near = near_of(
            &[(0, CELL0_A), (1, CELL1_A), (0, CELL0_B), (1, CELL1_B), (0, CELL0_C), (1, CELL1_C)].map(|(i, l)| (i, the_cell(l))),
        );
        let mut card = Card { held: [Held::Nothing; CASCADES], by: [0; CASCADES], changes: 0 };
        let (c2, c3) = (the_cell(CELL2_A), the_cell(CELL3_A));
        assert!(put(&mut card, 2, Held::Drawing(c2), 1));
        assert!(put(&mut card, 3, Held::Drawing(c3), 2));
        // The drawn frame: the title's words, to the bit.
        let drawn = view(VIEW_A);
        let (first, more) = paired(&drawn, &near, 2).unwrap();
        assert_eq!((first, more), (the_cell(CELL0_A), false));
        assert_eq!(moved(&drawn, &first, &card.held, 2), (drawn, None, 0.0));
        // The two resting frames: the title's own words lie whole texels
        // of the 768 from the drawing.
        let resting = [
            (VIEW_B, CELL0_B, [[-0.2478759, -0.0654632, 0.4640388], [-0.3273285, -0.0837211, 0.3967968]], [20.0, 28.0]),
            (VIEW_C, CELL0_C, [[-0.2417619, -0.0647093, 0.4630879], [-0.3255520, -0.0835020, 0.3961787]], [44.0, 64.0]),
        ];
        for (lines, own, want, texels) in resting {
            let view = view(lines);
            let (first, more) = paired(&view, &near, 2).unwrap();
            assert_eq!((first, more), (the_cell(own), false));
            let (p, left, most) = moved(&view, &first, &card.held, 2);
            assert_eq!(left, None);
            follows(&p, &view, (c2, c3), want);
            for i in 0..2 {
                let off = (f(view[60 + 4 * i]) - f(p[60 + 4 * i])) * 768.0;
                assert!((off - texels[i]).abs() < 0.01, "cascade {}: {off} texels", 2 + i);
            }
            assert!(most > 0.02);
        }
    }

    /// A far cascade drawn with a view that was not recognised is held
    /// unknown: its readers keep the title's words, the other far cascade
    /// follows its drawing.
    #[test]
    fn a_far_drawing_not_recognised_is_held_unknown() {
        let view = view(RESTING_VIEW);
        let card = [Held::Nothing, Held::Nothing, Held::Unseen, drawing(DRAWN_CELL3)];
        let (out, left, _) = moved(&view, &the_cell(RESTING_CELL0), &card, 2);
        assert_eq!(left, Some(at::BLIND));
        assert_eq!(out[44..48], view[44..48]);
        assert_eq!(out[60..64], view[60..64]);
        assert_ne!(out[64..67], view[64..67]);
    }

    /// Left as written: a far drawing of another cascade, none on the card.
    #[test]
    fn views_left_as_written() {
        let view = view(RESTING_VIEW);
        let first = the_cell(RESTING_CELL0);
        let wrong = [Held::Nothing, Held::Nothing, drawing(DRAWN_CELL3), drawing(DRAWN_CELL2)];
        assert_eq!(moved(&view, &first, &wrong, 2), (view, Some(at::OTHER_CELL), 0.0));
        assert_eq!(moved(&view, &first, &[Held::Nothing; CASCADES], 2), (view, Some(at::NO_CARD), 0.0));
    }

    /// The card takes every drawing that is not the one it holds, and the
    /// note that keeps a list from putting one twice tells them apart whole
    /// (the 6th's kept the low word of the centre's first coordinate as a
    /// double, 3 bits of it, and the first axis word: the same for these).
    #[test]
    fn the_card_takes_every_new_drawing() {
        let mut card = Card { held: [Held::Nothing; CASCADES], by: [0; CASCADES], changes: 0 };
        let c = the_cell(DRAWN_CELL3);
        let next = Cell { centre: [c.centre[0], c.centre[1] + 0.5, c.centre[2] - 0.25], ..c };
        assert_eq!((c.centre[0].to_bits() as u32, c.axes[0]), (next.centre[0].to_bits() as u32, next.axes[0]));
        assert_ne!((7u64, 3usize, Held::Drawing(c)), (7u64, 3usize, Held::Drawing(next)));
        assert_ne!((7u64, 3usize, Held::Drawing(c)), (8u64, 3usize, Held::Drawing(c)));
        assert!(put(&mut card, 3, Held::Drawing(c), 7));
        assert!(!put(&mut card, 3, Held::Drawing(c), 7));
        assert!(put(&mut card, 3, Held::Drawing(next), 8));
        // A view not recognised in the list that drew the cell: nothing;
        // in a later list: what the cell holds is unknown, until a drawing.
        assert!(!put(&mut card, 3, Held::Unseen, 8));
        assert!(put(&mut card, 3, Held::Unseen, 9));
        assert!(!put(&mut card, 3, Held::Unseen, 9));
        assert!(put(&mut card, 3, Held::Drawing(next), 9));
        assert!(!put(&mut card, 3, Held::Unseen, 9));
        assert_eq!(card.changes, 4);
        assert_eq!(card.held[2], Held::Nothing);
    }

    /// The far shadows' choice changed in the menu (`crate::farshadows`):
    /// the card's drawings and the near cells of the choice before are
    /// dropped. A resting frame's view is then left as the title wrote it
    /// until its frame's near cells and the new choice's first far drawing
    /// come, instead of being moved to a drawing the atlas no longer holds
    /// (the frames between were drawn whole, unseen).
    #[test]
    fn a_new_choice_forgets_the_drawings_of_the_last() {
        let view = view(RESTING_VIEW);
        let (c2, c3) = (the_cell(DRAWN_CELL2), the_cell(DRAWN_CELL3));
        let mut card = Card { held: [Held::Nothing; CASCADES], by: [0; CASCADES], changes: 0 };
        assert!(put(&mut card, 2, Held::Drawing(c2), 7));
        assert!(put(&mut card, 3, Held::Drawing(c3), 7));
        let mut near = near_of(&[(0, the_cell(RESTING_CELL0)), (1, the_cell(RESTING_CELL1))]);
        let first = paired(&view, &near, 2).expect("its frame's near cells").0;
        assert_ne!(moved(&view, &first, &card.held, 2).0, view);
        let before = (card.changes, near.changes);
        renewed(&mut card, &mut near);
        assert_eq!(card.held, [Held::Nothing; CASCADES]);
        assert_eq!(card.by, [0; CASCADES]);
        // The counts go on: a view dealt with before is dealt with again.
        assert!(card.changes > before.0 && near.changes > before.1);
        assert_eq!(paired(&view, &near, 2), Err(at::NO_NEAR));
        assert_eq!(moved(&view, &first, &card.held, 2), (view, Some(at::NO_CARD), 0.0));
        // The new choice's first far drawing (its first frame draws the far
        // cells) is taken, in any list, the list numbers being forgotten.
        assert!(put(&mut card, 2, Held::Drawing(c2), 7));
    }

    /// The near cells are kept once each, the latest last, cascades 0 and 1
    /// only.
    #[test]
    fn near_cells_kept() {
        let (d0, r0) = (the_cell(DRAWN_CELL0), the_cell(RESTING_CELL0));
        let mut near = near_of(&[(0, d0), (0, r0), (0, d0), (1, the_cell(DRAWN_CELL1)), (2, the_cell(DRAWN_CELL2))]);
        assert_eq!(near.cells[0], [d0, r0]);
        assert_eq!(near.cells[1].len(), 1);
        assert_eq!(near.changes, 3);
        for k in 0..2 * NEAR_KEPT as u32 {
            let mut c = d0;
            c.axes[0] = k;
            note_near(&mut near, 0, c);
        }
        assert_eq!(near.cells[0].len(), NEAR_KEPT);
        assert_eq!(near.cells[0].last().unwrap().axes[0], 2 * NEAR_KEPT as u32 - 1);
    }
}
