// Downloads transparent product PNGs at build time (LibrePods, pinned commit; artwork is Apple's).
import { mkdir, writeFile } from 'node:fs/promises';
const base = 'https://raw.githubusercontent.com/librepods-org/librepods/89356c08cea3db0b6b54792d9329d09a87cc85fa/android/app/src/main/res-apple/drawable';
await mkdir('public/models', { recursive: true });
const models = ['airpods_1', 'airpods_2', 'airpods_3', 'airpods_4', 'airpods_4_anc', 'airpods_pro_1', 'airpods_pro_2', 'airpods_pro_3'];
for (const model of models) for (const part of ['buds', 'case', 'left', 'right']) {
  const name = `${model}_${part}.png`;
  const res = await fetch(`${base}/${name}`);
  if (res.status === 404) { console.warn('missing', name); continue; }
  if (!res.ok) throw new Error(`${name}: ${res.status}`);
  const png = Buffer.from(await res.arrayBuffer());
  if (png[25] !== 6) console.warn('no alpha channel', name);
  await writeFile(`public/models/${name}`, png);
}

// Rotating AirPods Pro 2 animation for the lid popup (dark background).
const video = await fetch(base.replace('res-apple/drawable', 'res/raw-night') + '/connected.mp4');
if (video.ok) await writeFile('public/models/airpods_pro_2.mp4', Buffer.from(await video.arrayBuffer()));
else console.warn('missing animation', video.status);
