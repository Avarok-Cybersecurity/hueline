// Generates assets/mark.svg and assets/mark-ondark.svg: three coloured terminal lines and a cursor
// block, the two accents from assets/palette.json. Usage: node scripts/brand-mark.mjs
import { readFileSync, writeFileSync } from 'node:fs';

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('../assets/palette.json', import.meta.url), 'utf8'));
}

// Each line is a run of segments [x, width, colourKey]; rows sit on a 64 x 64 grid.
const ROWS = [
  { y: 12, segments: [[6, 30, 'hot'], [40, 18, 'cool']] },
  { y: 28, segments: [[6, 14, 'cool'], [24, 34, 'hot']] },
  { y: 44, segments: [[6, 24, 'hot']] },
];
const CURSOR = { x: 34, y: 44, width: 10, colour: 'cool' };
const H = 9;

export function markBody(colours) {
  const bars = ROWS.flatMap(({ y, segments }) =>
    segments.map(([x, w, key]) => `<rect x="${x}" y="${y}" width="${w}" height="${H}" rx="${H / 2}" fill="${colours[key]}"/>`),
  );
  const cursor = `<rect x="${CURSOR.x}" y="${CURSOR.y - 2}" width="${CURSOR.width}" height="${H + 4}" rx="1.5" fill="${colours[CURSOR.colour]}"/>`;
  return [...bars, cursor].join('\n  ');
}

function markSvg(name, colours) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colours)}
</svg>
`;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const p = loadPalette();
  writeFileSync(new URL('../assets/mark.svg', import.meta.url), markSvg(p.name, p.mark.light));
  writeFileSync(new URL('../assets/mark-ondark.svg', import.meta.url), markSvg(p.name, p.mark.dark));
  console.log('wrote assets/mark.svg and assets/mark-ondark.svg');
}
