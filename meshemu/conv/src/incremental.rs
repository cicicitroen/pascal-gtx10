//! Resident pair worker. stdin: one whitespace-separated batch per line.
//! stdout: one acknowledgement after recovery and after each batch.
use super::*;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};
use std::os::windows::fs::MetadataExt;

type Files = HashMap<String, u128>;

fn stamp(m: &fs::Metadata) -> u128 {
    if m.is_file() && m.len() > 0 {
        // Two writes within one Windows clock tick can have equal timestamps.
        ((m.last_write_time() as u128) << 64) | m.len() as u128
    } else {
        0
    }
}

fn scan(dir: &Path) -> std::io::Result<Files> {
    fs::read_dir(dir)?
        .map(|e| {
            let e = e?;
            Ok((
                e.file_name().to_string_lossy().into_owned(),
                stamp(&e.metadata()?),
            ))
        })
        .collect()
}

fn valid(pair: &str) -> bool {
    let id = |s: &str| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit());
    pair.split_once('_')
        .is_some_and(|(ms, ps)| id(ms) && (ps == "none" || id(ps)))
}

const EXT: [&str; 6] = [
    "vs10.dxil",
    "cs10.dxil",
    "meta10",
    "cv11.dxil",
    "meta11",
    "cv11.no",
];
type State = [u128; 8];

fn newer_input(s: State) -> bool {
    (s[0].max(s[1]) >> 64) > (s[2] >> 64)
}

fn state(pair: &str, dump: &Path, cache: &Path, listing: Option<(&Files, &Files)>) -> State {
    let (ms, ps) = pair.split_once('_').unwrap();
    let get = |dir: &Path, name: String, files: Option<&Files>| match files {
        Some(map) => map.get(&name).copied().unwrap_or(0),
        None => fs::metadata(dir.join(name)).map_or(0, |m| stamp(&m)),
    };
    let mut s = [0; 8];
    s[0] = get(dump, format!("{ms}.ms.dxil"), listing.map(|x| x.0));
    s[1] = if ps == "none" {
        1
    } else {
        get(dump, format!("{ps}.ps.dxil"), listing.map(|x| x.0))
    };
    for (i, ext) in EXT.iter().enumerate() {
        s[i + 2] = get(cache, format!("{pair}.{ext}"), listing.map(|x| x.1));
    }
    s
}

fn ready(s: State, corner: bool) -> bool {
    !s[..5].contains(&0)
        && (!corner || (s[5] != 0 && s[6] != 0 && s[7] == 0) || (s[6] == 0 && s[7] != 0))
}

// Use the directory listing for legacy adoption. Only the small Corner
// revision file needs opening, once per pair on the first run.
fn legacy_hit(cache: &Path, pair: &str, s: State, corner: bool) -> bool {
    if !ready(s, corner) || newer_input(s) {
        return false;
    }
    if !corner {
        return true;
    }
    let rev = format!("rev {CORNER_REV}");
    if s[5] != 0 && s[6] != 0 {
        return fs::read_to_string(cache.join(format!("{pair}.meta11")))
            .is_ok_and(|t| t.trim_end().ends_with(&rev));
    }
    s[6] == 0
        && fs::read_to_string(cache.join(format!("{pair}.cv11.no")))
            .is_ok_and(|t| t.starts_with(&format!("{rev}:")))
}

fn repair(
    dxc: &Dxc,
    dump: &Path,
    cache: &Path,
    pair: &str,
    corner: bool,
    s: State,
    old: Option<State>,
) -> ir::R<State> {
    let (ms, ps) = pair.split_once('_').unwrap();
    if s[0] == 0 || s[1] == 0 {
        return Err(ConvertError("missing shader input".into()));
    }
    let rebuild = s[2..5].contains(&0) || old.map_or(newer_input(s), |o| o[..5] != s[..5]);
    let invalidate = |ext: &str| match fs::remove_file(cache.join(format!("{pair}.{ext}"))) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(err(e)),
        _ => Ok(()),
    };
    // Invalidate completion markers before replacing any member of the set.
    if (rebuild || corner) && (s[6] != 0 || s[7] != 0) {
        invalidate("meta11")?;
        invalidate("cv11.no")?;
    }
    if rebuild && cache.join(format!("{pair}.vs10.dxil")).exists() {
        invalidate("vs10.dxil")?;
    }
    let mut prepared = None;
    convert_pair_with_ir(dxc, dump, cache, ms, ps, &mut prepared)?;
    if corner {
        corner_pair_with_ir(dxc, dump, cache, cache, ms, ps, prepared)?;
    }
    let after = state(pair, dump, cache, None);
    if !ready(after, corner) || after[..2] != s[..2] {
        return Err(ConvertError("incomplete output or changed input".into()));
    }
    Ok(after)
}

fn ack(ok: usize, failed: usize, hits: usize) -> Result<(), String> {
    writeln!(std::io::stdout().lock(), "{ok} {failed} {hits}").map_err(|e| e.to_string())
}

pub fn serve(dump: &Path, cache: &Path, jobs: usize) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    fs::create_dir_all(cache).map_err(io)?;
    let corner = exe_dir().join("..").join("corner.txt").exists() || env_set("MESHEMU_CORNER");
    let path = cache.join("pairs-v1.index");
    let header = format!(
        "v1 {:?} {} {} {:?} corner={CORNER_REV}/{corner}",
        std::env::var("MESHEMU_WAVE_READS").ok(),
        env_set("MESHEMU_EXACT"),
        env_set("MESHEMU_NO_VS_MODE"),
        std::env::var("MESHEMU_TEST_MAX_GROUPS").ok()
    );
    // The index is disposable. Bound the length before decompressing a damaged file.
    let data = fs::read(&path)
        .ok()
        .and_then(|bytes| {
            let (size, payload) = bytes.split_at_checked(4)?;
            let len = u32::from_le_bytes(size.try_into().ok()?) as usize;
            if len > 64 * 1024 * 1024 {
                return None;
            }
            String::from_utf8(lz4_flex::block::decompress(payload, len).ok()?).ok()
        })
        .unwrap_or_default();
    let mut rows = data.lines();
    let previous = rows.next().unwrap_or("");
    let same = previous == header;
    let same_base = previous.split(" corner=").next() == header.split(" corner=").next();
    let mut index = HashMap::<String, State>::new();
    for row in rows {
        let Some((pair, rest)) = row.split_once(' ') else {
            continue;
        };
        if !valid(pair) {
            continue;
        }
        if let Ok(s) = rest
            .split_whitespace()
            .map(|v| u128::from_str_radix(v, 16))
            .collect::<Result<Vec<u128>, _>>()
        {
            if let Ok(mut s) = State::try_from(s) {
                if !same_base {
                    s.fill(0);
                } else if !same {
                    s[5..].fill(0);
                }
                index.insert(pair.into(), s);
            }
        }
    }
    let mut listing = Some((scan(dump).map_err(io)?, scan(cache).map_err(io)?));
    let mut initial: Vec<_> = listing
        .as_ref()
        .unwrap()
        .0
        .keys()
        .filter_map(|k| k.strip_suffix(".pair"))
        .filter(|p| valid(p))
        .map(str::to_owned)
        .collect();
    initial.sort_unstable();
    let mut pool = (0..jobs)
        .map(|_| Dxc::load(&exe_dir()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut dirty = 0;
    let mut lines = std::io::stdin().lock().lines();
    let mut eof = false;
    let mut batch = initial;
    loop {
        let mut hits = 0;
        let mut failed = 0;
        let mut todo = Vec::new();
        let mut seen = HashSet::new();
        for pair in &batch {
            if !valid(pair) {
                failed += 1;
                continue;
            }
            if !seen.insert(pair) {
                continue;
            }
            let s = state(pair, dump, cache, listing.as_ref().map(|(a, b)| (a, b)));
            let old = index.get(pair).copied();
            if old == Some(s) && ready(s, corner) {
                hits += 1;
                continue;
            }
            // A Corner-only revision change never invalidates a valid v10 set.
            if old.is_none_or(|o| !same && same_base && o[..5] == s[..5])
                && legacy_hit(cache, pair, s, corner)
            {
                index.insert(pair.clone(), s);
                dirty += 1;
                hits += 1;
                continue;
            }
            todo.push((pair, s, old));
        }
        let next = AtomicUsize::new(0);
        let results = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for dxc in pool.iter_mut().take(todo.len()) {
                let (next, results, todo) = (&next, &results, &todo);
                scope.spawn(move || {
                    while let Some(&(pair, s, old)) = todo.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        let result = guarded(|| repair(dxc, dump, cache, pair, corner, s, old));
                        results.lock().unwrap().push((pair, s, result));
                    }
                });
            }
        });
        let mut ok = 0;
        for (pair, before, result) in results.into_inner().unwrap() {
            match result {
                Ok(s) => {
                    if s == before {
                        hits += 1
                    } else {
                        ok += 1
                    }
                    index.insert(pair.clone(), s);
                    dirty += 1;
                }
                Err(e) => {
                    failed += 1;
                    eprintln!("FAIL incremental {pair}: {e}");
                }
            }
        }
        let startup = listing.take().is_some();
        if dirty > 0 && (startup || dirty >= 128 || batch.is_empty()) {
            let mut bytes = format!("{header}\n");
            for (p, s) in &index {
                use std::fmt::Write;
                bytes.push_str(p);
                for t in s {
                    write!(bytes, " {t:x}").unwrap();
                }
                bytes.push('\n');
            }
            write(
                &path,
                lz4_flex::block::compress_prepend_size(bytes.as_bytes()),
            )
            .map_err(|e| e.to_string())?;
            dirty = 0;
        }
        if eof {
            break;
        }
        ack(ok, failed, hits)?;
        match lines.next().transpose().map_err(io)? {
            Some(line) => batch = line.split_whitespace().map(str::to_owned).collect(),
            None => {
                batch.clear();
                eof = true
            }
        }
    }
    Ok(())
}

#[test]
fn only_pair_ids_and_complete_sets() {
    let id = "0123456789abcdef0123456789abcdef";
    assert!(valid(&format!("{id}_none")) && valid(&format!("{id}_{id}")));
    assert!(!valid(&format!("../{id}_none")) && !valid(&format!("{id}_{id}_{id}")));
    assert!(!ready([1, 1, 1, 0, 1, 1, 1, 0], true));
    assert!(ready([1, 1, 1, 1, 1, 0, 0, 1], true));
    assert!(!ready([1; 8], true));
    assert!(!ready([1, 1, 1, 1, 1, 0, 1, 1], true));
}
