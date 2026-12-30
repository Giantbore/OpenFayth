//! Generator of the 0x01B00000 modules, translated in advance.
//! Usage: gen-modules <modules.bin> <interpreted_ops.rs> <output> [--measure]   (run by tools/generate.py)
//! Output: `<output>/aot_NN/`, `<output>/aot/src/tables.rs` and `words.bin`.
//! Semantics: the body of each instruction is the text of `interpreted_ops.rs` (that of the interpreter).
//! The fields that change from one module to another (internal addresses) are read again in RAM at run time.
use r5900::{decode_at, Class, Flow, Insn};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

const BASE: u32 = 0x01b0_0000;
/// Instructions per generated crate.
const PER_CRATE: usize = 34_000;

struct Module { cid: u32, data: Vec<u8>, funcs: Vec<(u32, u32)>, points: Vec<u32> }
impl Module {
    fn word_value(&self, o: u32) -> u32 {
        let o = o as usize;
        if o + 4 > self.data.len() { return 0; }
        u32::from_le_bytes(self.data[o..o + 4].try_into().unwrap())
    }
}

fn read_modules(path_value: &std::path::Path) -> Vec<Module> {
    let b = std::fs::read(path_value).expect("modules.bin absent : lancer tools/generate.py");
    let mut p = 0usize;
    let mut u = |p: &mut usize| { let v = u32::from_le_bytes(b[*p..*p + 4].try_into().unwrap()); *p += 4; v };
    let mut out = Vec::new();
    while p < b.len() {
        let (cid, n, nf, np) = (u(&mut p), u(&mut p) as usize, u(&mut p), u(&mut p));
        let data = b[p..p + n].to_vec();
        p += n;
        let funcs = (0..nf).map(|_| (u(&mut p), u(&mut p))).collect();
        let points = (0..np).map(|_| u(&mut p)).collect();
        out.push(Module { cid, data, funcs, points });
    }
    out
}

fn is_control(w: u32) -> bool { decode_at(w, BASE).is_control_flow() }
fn a_delay(w: u32) -> bool { decode_at(w, BASE).has_delay_slot() }

fn write_gpr(x: u32) -> Option<u32> {
    let op = x >> 26;
    match op {
        0 | 28 => Some((x >> 11) & 31),
        8..=15 | 24..=27 | 30 | 32..=39 | 55 => Some((x >> 16) & 31),
        3 => Some(31),
        16..=18 if matches!((x >> 21) & 31, 0..=2) => Some((x >> 16) & 31),
        _ => None,
    }
}

/// Mask per word (0 = whole word compared): internal address fields of the module (overlay_map.normalize rules).
fn masks(words_value: &[u32]) -> Vec<u32> {
    let mut marks: HashMap<u32, bool> = HashMap::new();
    words_value.iter().map(|&x| {
        let (op, rs, rt) = (x >> 26, (x >> 21) & 31, (x >> 16) & 31);
        let mut write_value = write_gpr(x);
        let mut m = 0;
        if op == 2 || op == 3 {
            let t = (x & 0x3ff_ffff) << 2;
            if (BASE..0x0210_0000).contains(&t) { m = 0x03ff_ffff; }
        } else if op == 15 && (0x10..0x210).contains(&(x & 0xffff)) {
            let internal = (0x1b0..0x210).contains(&(x & 0xffff));
            if internal { m = 0xffff; }
            marks.insert(rt, internal);
            write_value = None;
        } else if matches!(op, 9 | 13 | 25 | 30..=44 | 46 | 49 | 55 | 57 | 63) && marks.get(&rs) == Some(&true) {
            m = 0xffff;
        }
        if let Some(d) = write_value { marks.remove(&d); }
        m
    }).collect()
}

struct Stencil {
    /// Words of the first instance; the positions where `mask_value` is non-zero are set to zero there.
    words_value: Vec<u32>,
    mask_value: Vec<u32>,
    /// Start of blocks (word indices).
    starts: BTreeSet<u32>,
    instances: usize,
}

/// The whole `gen-modules` program, usable in-process. Statistics go to `log`; errors in the inputs or while
/// writing panic, as in the program. `measure` only counts, nothing is written.
pub fn run(input: &std::path::Path, ops: &std::path::Path, output: &std::path::Path, measure: bool, log: &mut dyn std::io::Write) {
    let modules = read_modules(input);

    // 1. one instance per (module, function); key = masked words.
    let mut keys_value: HashMap<(Vec<u32>, Vec<u32>), usize> = HashMap::new();
    let mut stencils: Vec<Stencil> = Vec::new();
    let mut values_value: Vec<Vec<(u32, bool)>> = Vec::new(); // per template: (value of the field, all equal)
    let mut tables: Vec<Vec<(u32, usize)>> = Vec::new();
    let mut exact: HashMap<&[u8], u32> = HashMap::new();
    let (mut nf, mut bytes_value) = (0usize, 0usize);
    for m in &modules {
        let mut table = Vec::new();
        // targets of the branches of the whole module (a function cut in two jumps backwards into its first half)
        let mut points = m.points.clone();
        for &(a, b) in &m.funcs {
            for o in (a..b).step_by(4) {
                let i = decode_at(m.word_value(o), BASE + o);
                if matches!(i.flow, Flow::Branch { .. } | Flow::Jump { .. }) && i.target >= BASE && i.target < BASE + m.data.len() as u32 {
                    points.push(i.target - BASE);
                }
            }
        }
        points.sort_unstable();
        points.dedup();
        for &(a, mut b) in &m.funcs {
            // the delay of a last jump belongs to the function
            if b > a && a_delay(m.word_value(b - 4)) && (b as usize) < m.data.len() { b += 4; }
            if b <= a || b as usize > m.data.len() { continue; }
            let words_value: Vec<u32> = (a..b).step_by(4).map(|o| m.word_value(o)).collect();
            nf += 1;
            bytes_value += (b - a) as usize;
            exact.entry(&m.data[a as usize..b as usize]).or_insert(b - a);
            let mq = masks(&words_value);
            let key_value: Vec<u32> = words_value.iter().zip(&mq).map(|(&w, &k)| w & !k).collect();
            let n = stencils.len();
            let g = *keys_value.entry((key_value.clone(), mq.clone())).or_insert(n);
            if g == n {
                values_value.push(words_value.iter().zip(&mq).map(|(&w, &k)| (w & k, true)).collect());
                stencils.push(Stencil { words_value: key_value, mask_value: mq, starts: BTreeSet::from([0]), instances: 0 });
            } else {
                for (v, (&w, &k)) in values_value[g].iter_mut().zip(words_value.iter().zip(&stencils[g].mask_value)) {
                    if v.0 != w & k { v.1 = false; }
                }
            }
            stencils[g].instances += 1;
            let len = words_value.len() as u32;
            // pointers and entries specific to this module
            let i0 = points.partition_point(|&p| p < a);
            for &p in points[i0..].iter().take_while(|&&p| p < b) { stencils[g].starts.insert((p - a) / 4); }
            for (k, &w) in words_value.iter().enumerate() {
                let i = decode_at(w, BASE + a + 4 * k as u32);
                if !i.is_control_flow() { continue; }
                // call return, fallback of a branch or of a trap
                let next_here = k as u32 + if i.has_delay_slot() { 2 } else { 1 };
                if next_here < len { stencils[g].starts.insert(next_here); }
                if matches!(i.flow, Flow::Branch { .. } | Flow::Jump { .. }) && i.target >= BASE + a && i.target < BASE + b {
                    stencils[g].starts.insert((i.target - BASE - a) / 4);
                }
            }
            table.push((a / 4, g));
        }
        table.sort_unstable();
        tables.push(table);
    }
    // fields identical in all the instances: constants (compared exactly)
    for (g, v) in stencils.iter_mut().zip(&values_value) {
        for (k, &(val, equal)) in v.iter().enumerate() {
            if g.mask_value[k] != 0 && equal { g.words_value[k] |= val; g.mask_value[k] = 0; }
        }
    }
    let oct_tpl: usize = stencils.iter().map(|g| g.words_value.len() * 4).sum();
    let relocs: usize = stencils.iter().map(|g| g.mask_value.iter().filter(|&&m| m != 0).count()).sum();
    let blocks: usize = stencils.iter().map(|g| g.starts.len()).sum();
    let controls: usize = stencils.iter().map(|g| g.words_value.iter().filter(|&&w| is_control(w)).count()).sum();
    let max_off = tables.iter().flatten().map(|&(o, _)| o).max().unwrap_or(0);
    let uniques_tables: BTreeSet<&Vec<(u32, usize)>> = tables.iter().collect();
    let _ = writeln!(log, "modules                  {}", modules.len());
    let _ = writeln!(log, "functions                {nf}");
    let _ = writeln!(log, "bytes of code            {bytes_value}");
    let _ = writeln!(log, "unique by byte           {} ({} bytes)", exact.len(), exact.values().map(|&v| v as usize).sum::<usize>());
    let _ = writeln!(log, "unique neutral addresses {} ({oct_tpl} bytes)", stencils.len());
    let _ = writeln!(log, "relocated fields in RAM  {relocs}");
    let _ = writeln!(log, "blocks                   {blocks}; checks {controls}");
    let _ = writeln!(log, "distinct tables {}; entries {}; max offset {max_off}", uniques_tables.len(), uniques_tables.iter().map(|t| t.len()).sum::<usize>());
    if measure { return; }
    emit_value(output, ops, &modules, &stencils, &tables, log);
}

// ---------------------------------------------------------------- emission

/// mnemonic -> text of the body, read from interpreted_ops.rs.
fn body_ops(path_value: &std::path::Path) -> HashMap<String, String> {
    let s = std::fs::read_to_string(path_value).expect("interpreted_ops.rs");
    let mut out = HashMap::new();
    for l in s.lines() {
        let l = l.trim_start();
        if !l.starts_with('"') { continue; }
        let Some((names_value, rest)) = l.split_once(" => |c, i| {") else { continue };
        let body_value = rest.strip_suffix("},").expect("match arms on one line");
        for n in names_value.split('|') { out.insert(n.trim().trim_matches('"').to_string(), body_value.trim().to_string()); }
    }
    out
}

struct Ctxe<'a> { ops: &'a HashMap<String, String>, mask_value: &'a [u32], words_value: &'a [u32] }

impl Ctxe<'_> {
    fn insn(&self, k: usize) -> Insn { decode_at(self.words_value[k], BASE + 4 * k as u32) }

    fn op(&self, k: usize) -> String {
        let i = self.insn(k);
        let reloc = self.mask_value[k] != 0;
        if i.mnemonic.starts_with("c.") && i.class == Class::Fpu && !self.ops.contains_key(i.mnemonic) {
            return format!("c.fcmp_s({}, {}, {});", i.funct, i.rd, i.rt);
        }
        let Some(body_value) = self.ops.get(i.mnemonic) else {
            let m = match i.class { Class::Mmi => "mmi", Class::VuMacro => "vu_macro", _ => "unimplemented" };
            // the whole word is used: never a masked field in these classes
            assert!(!reloc);
            return format!("c.{m}(0x{:08x});", i.word);
        };
        let imm = if reloc { format!("imm(c, b + {})", 4 * k) } else { format!("{}i32", i.imm) };
        let t = body_value
            .replace("i.rs as usize", &format!("{}usize", i.rs))
            .replace("i.rt as usize", &format!("{}usize", i.rt))
            .replace("i.rd as usize", &format!("{}usize", i.rd))
            .replace("i.sa as usize", &format!("{}usize", i.sa))
            .replace("i.imm", &format!("({imm})"));
        assert!(!t.contains("i."  ) || !t.contains("i.word"), "field not handled: {t}");
        if t.contains("let ") { format!("{{ {t} }}") } else { t }
    }
}

fn condition(i: &Insn) -> String {
    let (rs, rt) = (i.rs, i.rt);
    match i.mnemonic.trim_end_matches('l') {
        "beq" => if rs == rt { "true".into() } else { format!("c.u64({rs}) == c.u64({rt})") },
        "bne" => format!("c.u64({rs}) != c.u64({rt})"),
        "blez" => format!("c.i64({rs}) <= 0"),
        "bgtz" => format!("c.i64({rs}) > 0"),
        "bltz" | "bltza" => format!("c.i64({rs}) < 0"),
        "bgez" | "bgeza" => format!("c.i64({rs}) >= 0"),
        "bc1f" => "c.fcr31 & (1 << 23) == 0".into(),
        "bc1t" => "c.fcr31 & (1 << 23) != 0".into(),
        "bc2f" => "!c.vu_cond()".into(),
        "bc2t" => "c.vu_cond()".into(),
        _ => "false".into(),
    }
}

fn emit_function(out: &mut String, name_value: &str, g: &Stencil, ops: &HashMap<String, String>) {
    let n = g.words_value.len() as u32;
    let x = Ctxe { ops, mask_value: &g.mask_value, words_value: &g.words_value };
    let _ = writeln!(out, "pub extern \"C-unwind\" fn {name_value}(c: &mut Ctx, b: u32, mut o: u32) -> u64 {{\n    loop {{\n        match o {{");
    for &d in g.starts.iter().filter(|&&d| d < n) {
        let _ = writeln!(out, "            {d} => {{");
        let mut k = d;
        loop {
            let i = x.insn(k as usize);
            if !i.is_control_flow() {
                let _ = writeln!(out, "                {}", x.op(k as usize));
                k += 1;
                if k >= n {
                    let _ = writeln!(out, "                return WITHOUT_TICK | b.wrapping_add({}) as u64;", 4 * n);
                    break;
                }
                if g.starts.contains(&k) {
                    let _ = writeln!(out, "                o = {k};");
                    break;
                }
                continue;
            }
            control(out, &x, &i, k, n, g);
            break;
        }
        let _ = writeln!(out, "            }}");
    }
    let _ = writeln!(out, "            _ => return UNKNOWN | b.wrapping_add(o.wrapping_mul(4)) as u64,\n        }}\n    }}\n}}");
}

fn control(out: &mut String, x: &Ctxe, i: &Insn, k: u32, n: u32, g: &Stencil) {
    let pc = format!("b.wrapping_add({})", 4 * k);
    let next_here = format!("b.wrapping_add({})", 4 * k + 8);
    // the delay outside a function (truncated module) is not translated
    let delay_value = |out: &mut String| {
        if k + 1 < n { let _ = writeln!(out, "                {}", x.op(k as usize + 1)); }
    };
    macro_rules! l { ($($a:tt)*) => {{ let _ = writeln!(out, "                {}", format!($($a)*)); }} }
    if i.flow != Flow::Trap && i.has_delay_slot() && k + 1 >= n {
        l!("return UNKNOWN | {pc} as u64;");
        return;
    }
    match i.flow {
        Flow::Branch { likely, link } => {
            l!("let taken = {};", condition(i));
            if link { l!("c.set32(31, {next_here});"); }
            if likely {
                l!("if taken {{");
                delay_value(out);
                l!("}}");
            } else {
                delay_value(out);
            }
            let target_value = k as i64 + 1 + i.imm as i64;
            let fallback = k + 2;
            let va = |t: i64| -> String {
                if t >= 0 && t < n as i64 && g.starts.contains(&(t as u32)) {
                    format!("if !tic(c, b.wrapping_add({})) {{ return stop(c); }} o = {t};", 4 * t)
                } else {
                    format!("return b.wrapping_add({}i32 as u32) as u64;", 4 * t)
                }
            };
            l!("if taken {{ {} }} else {{ {} }}", va(target_value), va(fallback as i64));
        }
        Flow::Jump { link } => {
            if link { l!("c.set32(31, {next_here});"); }
            let target_value = if x.mask_value[k as usize] != 0 {
                l!("let t = jump_value(c, {pc});");
                "t".to_string()
            } else {
                format!("0x{:08x}u32", (x.words_value[k as usize] & 0x03ff_ffff) << 2)
            };
            delay_value(out);
            l!("return DRAWING | {target_value} as u64;");
        }
        Flow::Indirect { link } => {
            l!("let t = c.u32({});", i.rs);
            if link { l!("c.set32({}, {next_here});", i.rd); }
            delay_value(out);
            l!("return DRAWING | t as u64;");
        }
        Flow::Return => {
            l!("let t = c.u32(31);");
            delay_value(out);
            l!("return t as u64;");
        }
        Flow::Trap => match i.mnemonic {
            "eret" => l!("return c.eret() as u64;"),
            "syscall" => { l!("c.pc = {pc}; c.syscall();"); l!("return b.wrapping_add({}) as u64;", 4 * k + 4); }
            "break" => { l!("c.breakpoint();"); l!("return b.wrapping_add({}) as u64;", 4 * k + 4); }
            _ => { l!("c.trap(0x{:08x});", i.word); l!("return b.wrapping_add({}) as u64;", 4 * k + 4); }
        },
        Flow::Next => unreachable!(),
    }
}

/// Writes only if the content changes (incremental recompilation).
fn write_value(p: std::path::PathBuf, s: String) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    if std::fs::read_to_string(&p).ok().as_deref() != Some(&s) { std::fs::write(p, s).unwrap(); }
}

fn emit_value(here_value: &std::path::Path, ops: &std::path::Path, modules: &[Module], stencils: &[Stencil], tables: &[Vec<(u32, usize)>], log: &mut dyn std::io::Write) {
    let ops = body_ops(ops);
    // distribution: crates of similar size
    let mut batches: Vec<Vec<usize>> = vec![Vec::new()];
    let mut t = 0;
    for (k, g) in stencils.iter().enumerate() {
        if t > PER_CRATE { batches.push(Vec::new()); t = 0; }
        t += g.words_value.len();
        batches.last_mut().unwrap().push(k);
    }
    let crates = "../../../../crates";
    for (n, batch_value) in batches.iter().enumerate() {
        let dir = here_value.join(format!("aot_{n:02}"));
        write_value(dir.join("Cargo.toml"), format!("[package]\nname = \"maot_{n:02}\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"GPL-3.0-or-later\"\n\n[dependencies]\ngame-abi = {{ path = \"{crates}/game-abi\" }}\nmaot_base = {{ path = \"{crates}/maot_base\" }}\n"));
        let mut s = String::from("//! GENERATED by modules_aot/generator: do not edit.\n#![allow(unused_imports, unused_variables, unused_mut, unused_parens, unused_braces, non_snake_case, clippy::all)]\nuse maot_base::*;\nuse game_abi::{Ctx, OptAddr};\n\n");
        for &k in batch_value { emit_function(&mut s, &format!("g{k}"), &stencils[k], &ops); }
        write_value(dir.join("src/lib.rs"), s);
    }
    // tables
    let mut s = String::from("// GENERATED by modules_aot/generator: do not edit.\n");
    let mut blob: Vec<u8> = Vec::new(); // words of all the templates
    let mut rel: Vec<u16> = Vec::new(); // positions read back: index << 1 | jump
    s.push_str("pub static STENCILS: &[Stencil] = &[\n");
    for (n, batch_value) in batches.iter().enumerate() {
        for &k in batch_value {
            let g = &stencils[k];
            let (d, r0) = (blob.len(), rel.len());
            for &w in &g.words_value { blob.extend_from_slice(&w.to_le_bytes()); }
            for (j, &m) in g.mask_value.iter().enumerate() {
                if m != 0 { assert!(j < 0x8000); rel.push((j as u16) << 1 | (m == 0x03ff_ffff) as u16); }
            }
            let _ = writeln!(s, "Stencil{{d:{},n:{},r:{r0},nr:{},f:maot_{n:02}::g{k}}},", d / 4, g.words_value.len(), rel.len() - r0);
        }
    }
    s.push_str("];\n");
    let _ = writeln!(s, "pub static WORDS: &[u8] = include_bytes!(\"words.bin\");");
    let _ = writeln!(s, "pub static REREAD: &[u16] = &{rel:?};");
    // module tables: entry = offset in words << 14 | template
    assert!(stencils.len() < 1 << 14);
    let mut views: BTreeMap<Vec<u32>, usize> = BTreeMap::new();
    let mut inputs: Vec<u32> = Vec::new();
    let mut mods = String::new();
    for (m, t) in modules.iter().zip(tables) {
        let v: Vec<u32> = t.iter().map(|&(o, g)| { assert!(o < 1 << 18); o << 14 | g as u32 }).collect();
        let d = *views.entry(v.clone()).or_insert_with(|| { inputs.extend(&v); inputs.len() - v.len() });
        let _ = writeln!(mods, "Module{{cid:{},key_value:[0x{:x},0x{:x},0x{:x}],d:{d},n:{}}},", m.cid, m.word_value(0), m.word_value(4), m.word_value(28), v.len());
    }
    let _ = writeln!(s, "pub static INPUTS: &[u32] = &{inputs:?};");
    let _ = writeln!(s, "pub static MODULES: &[Module] = &[\n{mods}];");
    std::fs::write(here_value.join("aot/src/words.bin"), &blob).unwrap();
    write_value(here_value.join("aot/src/tables.rs"), s);
    let deps: String = (0..batches.len()).map(|n| format!("maot_{n:02} = {{ path = \"../aot_{n:02}\" }}\n")).collect();
    write_value(here_value.join("aot/Cargo.toml"), format!("[package]\nname = \"modules_aot\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"GPL-3.0-or-later\"\n\n[dependencies]\ngame-abi = {{ path = \"{crates}/game-abi\" }}\nmaot_base = {{ path = \"{crates}/maot_base\" }}\n{deps}"));
    let _ = writeln!(log, "crates {}; templates {} bytes; relocated fields {}; table entries {}", batches.len(), blob.len(), rel.len(), inputs.len());
}
