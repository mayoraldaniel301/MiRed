// Comprueba que la landing no tenga enlaces ni imágenes rotas.
// Uso: node scripts/verificar-landing.mjs
import { existsSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const landing = join(root, 'landing');
const html = readFileSync(join(landing, 'index.html'), 'utf8');
const errors = [];

const attrs = [...html.matchAll(/(?:src|href)="([^"]+)"/g)].map((m) => m[1]);
const ids = new Set([...html.matchAll(/id="([^"]+)"/g)].map((m) => m[1]));

for (const ref of attrs) {
  if (ref.startsWith('http://') || ref.startsWith('https://') || ref.startsWith('mailto:')) continue;
  if (ref.startsWith('#')) {
    if (ref.length > 1 && !ids.has(ref.slice(1))) errors.push(`Ancla sin destino: ${ref}`);
    continue;
  }
  const target = join(landing, ref.split('#')[0].split('?')[0]);
  if (!existsSync(target)) {
    errors.push(`Archivo que falta: ${ref}`);
  } else if (statSync(target).size < 100) {
    errors.push(`Archivo sospechosamente pequeño: ${ref}`);
  }
}

const required = ['#descargar', '#funciones', '#wifi', '#como', '#seguridad', '#faq'];
for (const r of required) {
  if (!ids.has(r.slice(1))) errors.push(`Falta la sección ${r}`);
}
if (!html.includes('https://github.com/mayoraldaniel301/MiRed/releases/latest')) {
  errors.push('Falta el enlace real de descarga a la release');
}
if (!html.includes('movil-inicio.png') || !html.includes('escritorio-inicio.png')) {
  errors.push('Faltan capturas reales en la landing');
}
if (!html.includes('escritorio-wifi.png') || !html.includes('movil-wifi.png')) {
  errors.push('Faltan las capturas de la vista Wi-Fi en la landing');
}
if (/Última versión · v0\.1/.test(html) || /badge"><i><\/i> v0\.1/.test(html)) {
  errors.push('La landing todavía anuncia la versión v0.1 como actual');
}
if (!/Última versión · v2\.0\.1/.test(html)) {
  errors.push('La landing no anuncia la v2.0.1 como última versión');
}

if (errors.length) {
  console.error('Landing con problemas:');
  for (const e of errors) console.error(' - ' + e);
  process.exit(1);
}
console.log(`Landing OK: ${attrs.length} referencias revisadas.`);
