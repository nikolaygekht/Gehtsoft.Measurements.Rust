// Development check, not part of the crate. Run from the measurements/ folder, e.g.
//   node tools/compare-unit-tables.js ../../Gehtsoft.Measurements/Gehtsoft.Measurements/DistanceUnit.cs src/units/distance.rs
// Compares the unit tables of the C# enums with the Rust define_units! tables:
// names (exact code points), alternative names, accuracy, conversion ops and factors.
// usage: node tools/compare-unit-tables.js <cs-file> <rs-file>
const fs = require('fs');
const [csFile, rsFile] = process.argv.slice(2);

const lit = s => JSON.parse(s.replace(/\\'/g, "'"));
// A factor is a number or a simple arithmetic expression of numbers (`4.54609 / 1.609344`).
// Anything else, or a non-finite result, aborts: NaN would serialize as `null` on both sides
// and hide a mismatch.
const num = s => {
  const expr = s.replace(/_/g, '').trim();
  if (!/^[0-9.eE+\-*/() ]+$/.test(expr)) throw new Error(`unsupported factor: ${s}`);
  const value = Function(`"use strict"; return (${expr});`)();
  if (!Number.isFinite(value)) throw new Error(`non-finite factor: ${s}`);
  return value;
};
// Limitation: an attribute between [Conversion] and the member name (e.g. [Obsolete]) is not
// matched; such a unit shows up as a count mismatch, not as a silent pass.
const cp = s => [...s].map(c => 'U+' + c.codePointAt(0).toString(16).toUpperCase().padStart(4, '0')).join(' ');

const STR = '"(?:[^"\\\\]|\\\\.)*"';

function parseCs(text) {
  const units = [];
  const re = new RegExp(
    `\\[Unit\\((${STR})(?:\\s*,\\s*(${STR}))?\\s*,\\s*(\\d+)\\)\\]\\s*` +
    `\\[Conversion\\(([^\\]]*)\\)\\]\\s*(?://[^\\n]*\\s*)*(\\w+)`, 'g');
  for (const m of text.matchAll(re)) {
    const args = m[4].split(',').map(s => s.trim());
    const ops = [];
    for (let i = 0; i < args.length; i++) {
      const op = args[i].replace('ConversionOperation.', '');
      if (['Base', 'Negate', 'Tan', 'Atan'].includes(op)) { ops.push([op]); if (args[i + 1] !== undefined && !args[i + 1].startsWith('Conversion')) i++; }
      else { ops.push([op, num(args[i + 1])]); i++; }
    }
    units.push({ id: m[5], name: lit(m[1]), alt: m[2] ? lit(m[2]) : null, acc: +m[3], ops });
  }
  return units;
}

function parseRs(text) {
  const units = [];
  const re = new RegExp(`(\\w+)\\s*:\\s*(${STR})(?:\\s*\\|\\s*(${STR}))?\\s*,\\s*(\\d+)\\s*=>\\s*([^;]*);`, 'g');
  for (const m of text.matchAll(re)) {
    const ops = [...m[5].matchAll(/(\w+)(?:\(([^)]*)\))?/g)].map(o => o[2] === undefined ? [o[1]] : [o[1], num(o[2])]);
    units.push({ id: m[1], name: lit(m[2]), alt: m[3] ? lit(m[3]) : null, acc: +m[4], ops });
  }
  return units;
}

const cs = parseCs(fs.readFileSync(csFile, 'utf8'));
const rs = parseRs(fs.readFileSync(rsFile, 'utf8'));
let bad = 0;
if (cs.length !== rs.length) { console.log(`count: C# ${cs.length}, Rust ${rs.length}`); bad++; }
for (let i = 0; i < Math.max(cs.length, rs.length); i++) {
  const a = cs[i], b = rs[i];
  const ja = JSON.stringify(a), jb = JSON.stringify(b);
  if (ja !== jb) {
    bad++;
    console.log(`#${i} differs\n  C#:   ${ja}\n  Rust: ${jb}`);
    if (a && b && a.name !== b.name) console.log(`  name code points: C# ${cp(a.name)} / Rust ${cp(b.name)}`);
  }
}
console.log(`${rsFile.split(/[\\/]/).pop()}: ${cs.length} C# units, ${rs.length} Rust units, ${bad} mismatch(es)`);
process.exitCode = bad ? 1 : 0;
