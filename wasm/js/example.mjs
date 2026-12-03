import { readFileSync } from 'node:fs';
import { ConjunctionError, load } from './conjunction.js';

const m = await load(readFileSync(process.argv[2]));
const s1 = { r: [0, 0, 0], v: [0, 0, 0] };
const s2 = { r: [3, 4, 0], v: [-1, 0, 0] };
const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
console.log('closestApproach:', JSON.stringify(m.f64.closestApproach(s1, s2)));
console.log('principal2d:', JSON.stringify(m.f64.principal2d(4, 0, 1)));
console.log('normalInterval:', m.f64.normalInterval(-1, 1));
console.log('pcFoster:', m.f64.pcFoster(e, 0.5));
console.log('encounterDuration (f32):', m.f32.encounterDuration(3, 2, 5));
try {
  m.f64.pcFoster(e, -1);
} catch (error) {
  if (!(error instanceof ConjunctionError)) throw error;
  console.log('error:', error.status, error.code, error.input, error.reason);
}
