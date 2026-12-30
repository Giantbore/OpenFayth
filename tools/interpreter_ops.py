"""Builds `interpreted_ops.rs`, the instruction table of the fallback interpreter, from the rules of the
translator (crates/ps2-emit/src/lib.rs), so that interpreted and translated code have the same effects.
No game data is involved."""
import pathlib
import re


def _end(text, i):
    """Index after the bracket that closes text[i], ignoring strings."""
    depth, quoted = 0, False
    while True:
        c = text[i]
        if quoted:
            if c == '\\':
                i += 1
            elif c == '"':
                quoted = False
        elif c == '"':
            quoted = True
        elif c in '({':
            depth += 1
        elif c in ')}':
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1


def _body(arm):
    out = []
    for m in re.finditer(r'l!\(', arm):
        x = arm[m.end():_end(arm, m.end() - 1) - 1]
        k = re.match(r'\s*"((?:[^"\\]|\\.)*)"\s*,?((?:.|\n)*)$', x)
        f = k[1]
        args = k[2].strip().rstrip(',').strip()
        f = f.replace('{ea}', '(c.u32(rs).wrapping_add(i.imm as u32))').replace('0x{imm:08x}', '(i.imm as u32)')
        f = re.sub(r'\{w:08x\}', '', f)
        if '0x{:04x}' in f:
            args = '(%s) as u64' % args
        if args:
            f = re.sub(r'(0x)?\{(:[0-9a-z]+)?\}(i64|u64)?',
                       lambda k: '((%s)%s)' % (args, (' as ' + k[3]) if k[3] else ''), f)
        f = re.sub(r'\{(rs|rt|rd|sa)\}', r'\1', f).replace('{{', '{').replace('}}', '}')
        out.append(f)
    return ' '.join(x for x in out if not x.startswith('//'))


def build(emitter_source):
    s = emitter_source
    a = s.index('        match i.mnemonic {\n            // ------------------------------------------------------ arithmetique')
    b = s.index('            // ------------------------------------------------------------- fallback', a)
    t = re.sub(r'^\s*//.*$', '', s[a:b], flags=re.M)
    arms = []
    for m in re.finditer(r'^            ("[^\n]*?)\s*=>\s*(?=l!|\{)', t, re.M):
        j = t.index('(' if t[m.end()] == 'l' else '{', m.end())
        arms.append((m[1], t[m.end():_end(t, j)]))
    out = ["// Instruction table of the fallback interpreter, written by tools/interpreter_ops.py from the rules of ps2-emit. Nothing of the game.", 'use ps2_rt::Ctx;',
           'use r5900::{Class, Insn};', 'pub type Op = fn(&mut Ctx, &Insn);', '',
           '#[allow(unused_variables, unused_parens, clippy::all)]', 'pub fn operation(i: &Insn) -> Op {',
           '    match i.mnemonic {']
    for names, arm in arms:
        c = _body(arm)
        v = ''.join('let %s = i.%s as usize; ' % (r, r) for r in ('rs', 'rt', 'rd') if re.search(r'\b%s\b' % r, c))
        v += 'let sa = i.sa as usize; ' if re.search(r'\bsa\b', c.replace('c.sa', '')) else ''
        v += 'let imm = i.imm as u32; ' if re.search(r'(?<!\.)\bimm\b', c) else ''
        out.append('        %s => |c, i| { %s%s },' % (names.replace('\n', ' '), v, c))
    out += ['        m if m.starts_with("c.") && i.class == Class::Fpu => |c, i| { c.fcmp_s(i.funct, i.rd as usize, i.rt as usize); },',
            '        _ => match i.class {', '            Class::Mmi => |c, i| c.mmi(i.word),',
            '            Class::VuMacro => |c, i| c.vu_macro(i.word),',
            '            _ => |c, i| c.unimplemented(i.word),', '        },', '    }', '}']
    return '\n'.join(out) + '\n'


if __name__ == "__main__":
    root = pathlib.Path(__file__).resolve().parent.parent
    emitter = (root / "crates/ps2-emit/src/lib.rs").read_text(encoding="utf-8")
    (root / "crates/dispatch/src/interpreted_ops.rs").write_text(build(emitter), encoding="utf-8", newline="\n")
