// Capturas reales de MiRed (app) y de la landing usando Chrome headless por CDP.
// Solo para documentación y comprobaciones visuales. No forma parte de la app.
// Uso:
//   node scripts/capturas.mjs app      -> docs/capturas/*.png  (requiere MiRed abierto en http://127.0.0.1:18082)
//   node scripts/capturas.mjs landing  -> carpeta temporal (o OUT_DIR) con capturas de landing/index.html
import { spawn } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const CHROME = process.env.CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const PORT = 9333;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitForDebugger() {
  for (let i = 0; i < 80; i++) {
    try {
      const r = await fetch(`http://127.0.0.1:${PORT}/json/version`);
      if (r.ok) return;
    } catch {
      /* todavía arrancando */
    }
    await sleep(250);
  }
  throw new Error('Chrome no abrió el puerto de depuración');
}

class CDP {
  constructor(ws) {
    this.ws = ws;
    this.id = 0;
    this.pending = new Map();
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message));
        else resolve(msg.result);
      }
    });
  }
  send(method, params = {}) {
    const id = ++this.id;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
}

async function openTarget() {
  const res = await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: 'PUT' });
  const target = await res.json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve);
    ws.addEventListener('error', reject);
  });
  return { cdp: new CDP(ws), ws, targetId: target.id };
}

async function pageText(cdp) {
  const r = await cdp.send('Runtime.evaluate', { expression: 'document.body ? document.body.innerText : ""', returnByValue: true });
  return String(r.result?.value ?? '');
}

async function capture(cdp, { url, out, width, height, mobile = false, dsf = 1, fullPage = false, scrollY = 0, wait = 3500, untilText = null }) {
  await cdp.send('Page.enable');
  await cdp.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: dsf, mobile });
  await cdp.send('Page.navigate', { url });
  await sleep(600);
  await cdp.send('Runtime.evaluate', { expression: 'window.scrollTo(0, 0)' });
  await sleep(wait);
  if (untilText) {
    for (let i = 0; i < 40; i++) {
      const text = await pageText(cdp);
      if (text.includes(untilText) && !text.includes('Midiendo latencias')) break;
      await sleep(500);
    }
  }
  if (scrollY) {
    await cdp.send('Runtime.evaluate', { expression: `window.scrollTo(0, ${scrollY})` });
    await sleep(800);
  }
  const params = { format: 'png', fromSurface: true };
  if (fullPage) {
    const m = await cdp.send('Page.getLayoutMetrics');
    const size = m.cssContentSize || m.contentSize;
    params.captureBeyondViewport = true;
    params.clip = { x: 0, y: 0, width: size.width, height: Math.min(size.height, 7000), scale: 1 };
  }
  const shot = await cdp.send('Page.captureScreenshot', params);
  const buf = Buffer.from(shot.data, 'base64');
  writeFileSync(out, buf);
  console.log(`OK ${out} (${(buf.length / 1024).toFixed(0)} KB)`);
}

async function main() {
  const mode = process.argv[2] || 'app';
  const appUrl = process.env.MIRED_URL || 'http://127.0.0.1:18082';
  const profile = join(tmpdir(), 'mired-cdp-profile');
  rmSync(profile, { recursive: true, force: true });
  const chrome = spawn(
    CHROME,
    ['--headless=new', `--remote-debugging-port=${PORT}`, `--user-data-dir=${profile}`, '--hide-scrollbars', '--no-first-run', '--disable-gpu', '--force-device-scale-factor=1', 'about:blank'],
    { stdio: 'ignore' }
  );
  try {
    await waitForDebugger();
    const { cdp, ws, targetId } = await openTarget();
    if (mode === 'app') {
      const dir = join(ROOT, 'docs', 'capturas');
      mkdirSync(dir, { recursive: true });
      const p = (name) => join(dir, name);
      await capture(cdp, { url: `${appUrl}/#/inicio`, out: p('escritorio-inicio.png'), width: 1440, height: 1000, fullPage: true, wait: 4500, untilText: 'Tu red está' });
      await capture(cdp, { url: `${appUrl}/#/dispositivos`, out: p('escritorio-dispositivos.png'), width: 1440, height: 1000, wait: 3500 });
      await capture(cdp, { url: `${appUrl}/#/salud`, out: p('escritorio-salud.png'), width: 1440, height: 1000, fullPage: true, wait: 4500, untilText: 'Consejos de seguridad' });
      await capture(cdp, { url: `${appUrl}/#/historial`, out: p('escritorio-historial.png'), width: 1440, height: 1000, fullPage: true, wait: 4000 });
      await capture(cdp, { url: `${appUrl}/#/wifi`, out: p('escritorio-wifi.png'), width: 1440, height: 1250, wait: 4500, untilText: 'Análisis de canales' });
      await capture(cdp, { url: `${appUrl}/#/inicio`, out: p('movil-inicio.png'), width: 390, height: 844, mobile: true, dsf: 2, wait: 4500, untilText: 'Tu red está' });
      await capture(cdp, { url: `${appUrl}/#/inicio`, out: p('movil-mapa.png'), width: 390, height: 844, mobile: true, dsf: 2, scrollY: 600, wait: 4500, untilText: 'Tu red está' });
      await capture(cdp, { url: `${appUrl}/#/dispositivos`, out: p('movil-dispositivos.png'), width: 390, height: 844, mobile: true, dsf: 2, wait: 3500 });
      await capture(cdp, { url: `${appUrl}/#/salud`, out: p('movil-salud.png'), width: 390, height: 844, mobile: true, dsf: 2, wait: 4500, untilText: 'Consejos de seguridad' });
      await capture(cdp, { url: `${appUrl}/#/wifi`, out: p('movil-wifi.png'), width: 390, height: 844, mobile: true, dsf: 2, wait: 4500, untilText: 'Análisis de canales' });
    } else if (mode === 'wifi-extra') {
      // Revisión visual de la vista Wi-Fi: pestaña 2,4 GHz en escritorio y gráfica en móvil.
      const dir = process.env.OUT_DIR || join(tmpdir(), 'mired-wifi-shots');
      mkdirSync(dir, { recursive: true });
      const p = (name) => join(dir, name);
      await capture(cdp, { url: `${appUrl}/#/wifi`, out: p('wifi-movil-canal.png'), width: 390, height: 844, mobile: true, dsf: 2, scrollY: 1150, wait: 4500, untilText: 'Análisis de canales' });
      await capture(cdp, { url: `${appUrl}/#/wifi`, out: p('wifi-24-antes.png'), width: 1440, height: 1000, wait: 4500, untilText: 'Análisis de canales' });
      await cdp.send('Runtime.evaluate', { expression: `[...document.querySelectorAll('.ch-card .chip')].find((b) => b.textContent.includes('2,4')).click()` });
      await sleep(900);
      await cdp.send('Runtime.evaluate', { expression: `document.querySelector('.ch-card').scrollIntoView({ block: 'start' })` });
      await sleep(600);
      const shot = await cdp.send('Page.captureScreenshot', { format: 'png', fromSurface: true });
      writeFileSync(p('wifi-24.png'), Buffer.from(shot.data, 'base64'));
      console.log(`OK ${p('wifi-24.png')}`);
    } else if (mode === 'landing') {
      const url = process.env.LANDING_URL || `file:///${join(ROOT, 'landing', 'index.html').replace(/\\/g, '/')}`;
      const dir = process.env.OUT_DIR || join(tmpdir(), 'mired-landing-shots');
      mkdirSync(dir, { recursive: true });
      const p = (name) => join(dir, name);
      await capture(cdp, { url, out: p('landing-desktop-hero.png'), width: 1440, height: 950, wait: 1800 });
      await capture(cdp, { url, out: p('landing-desktop-full.png'), width: 1440, height: 950, fullPage: true, wait: 1800 });
      await capture(cdp, { url, out: p('landing-mobile-hero.png'), width: 390, height: 844, mobile: true, dsf: 2, wait: 1800 });
      await capture(cdp, { url, out: p('landing-mobile-mid.png'), width: 390, height: 844, mobile: true, dsf: 2, scrollY: 1500, wait: 1800 });
      await capture(cdp, { url, out: p('landing-mobile-full.png'), width: 390, height: 844, mobile: true, dsf: 2, fullPage: true, wait: 1800 });
    } else if (mode === 'landing-sections') {
      // Revisión visual por secciones (viewport completo en cada ancla), escritorio y móvil.
      const url = process.env.LANDING_URL || `file:///${join(ROOT, 'landing', 'index.html').replace(/\\/g, '/')}`;
      const dir = process.env.OUT_DIR || join(tmpdir(), 'mired-landing-shots');
      mkdirSync(dir, { recursive: true });
      const sections = ['funciones', 'wifi', 'capturas', 'como', 'seguridad', 'descargar', 'faq'];
      for (const [label, width, height, mobile, dsf] of [['d', 1440, 950, false, 1], ['m', 390, 844, true, 2]]) {
        await cdp.send('Page.enable');
        await cdp.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: dsf, mobile });
        await cdp.send('Page.navigate', { url: 'about:blank' });
        await sleep(300);
        await cdp.send('Page.navigate', { url });
        await sleep(1500);
        for (const id of sections) {
          await cdp.send('Runtime.evaluate', { expression: `document.getElementById('${id}').scrollIntoView({ behavior: 'instant', block: 'start' })` });
          await sleep(700);
          const shot = await cdp.send('Page.captureScreenshot', { format: 'png', fromSurface: true });
          const out = join(dir, `sec-${label}-${id}.png`);
          writeFileSync(out, Buffer.from(shot.data, 'base64'));
          console.log(`OK ${out}`);
        }
      }
    } else {
      console.log('Modo desconocido. Usa: app | landing | landing-sections');
    }
    ws.close();
    await fetch(`http://127.0.0.1:${PORT}/json/close/${targetId}`).catch(() => undefined);
  } finally {
    chrome.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
