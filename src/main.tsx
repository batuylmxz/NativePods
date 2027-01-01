import { Component, ReactNode, useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getVersion } from '@tauri-apps/api/app';
import { getCurrentWindow } from '@tauri-apps/api/window';
import appIcon from '../src-tauri/icons/icon.png';
import './tokens.css';

type Mode = 'Unknown' | 'Off' | 'Transparency' | 'Adaptive' | 'NoiseCancellation';
type Model = { id: string; name: string; form: 'earbuds' | 'in_ear_pro' | 'over_ear' | 'unknown'; anc: boolean; adaptive: boolean; transparency: boolean; caseBattery: boolean; separateBuds: boolean; asset: string };
type State = { model: Model; connected: boolean; left: { battery: number | null; inEar: boolean }; right: { battery: number | null; inEar: boolean }; charging: boolean[]; inCase: boolean[]; caseBattery: number | null; mode: Mode; conversation: boolean; mock: boolean; status: string; controls: Record<string, number> };
type Dev = { id: string; name: string; active: boolean };
type Audio = { volume: number; outputs: Dev[]; inputs: Dev[] };
type Link = { action: 'disconnect' | 'connect' | 'none'; busy: boolean; error: string | null };

const call = <T,>(cmd: string, args?: Record<string, unknown>) => invoke<T>(cmd, args).catch(e => { console.error(cmd, e); return undefined; });
const send = (type: string, value?: unknown) => call('send', { command: { type, value } });
const names: Record<string, string> = { Off: 'Off', Transparency: 'Transparency', Adaptive: 'Adaptive', NoiseCancellation: 'Noise Cancellation' };
const person = 'M12 7.5a3 3 0 100 6 3 3 0 000-6zM6 20c0-3.500 2.700-5 6-5s6 1.500 6 5z';
const extra: Record<string, string> = { Transparency: 'M5.5 12a6.500 6.500 0 0113 0', Adaptive: 'M19 3v5M16.500 5.500h5', NoiseCancellation: 'M6 14a7 7 0 1112 0M3.500 15a9.500 9.500 0 1117 0' };

const Icon = ({ mode }: { mode: string }) => (
  <svg viewBox="0 0 24 24" width="22" height="22" className="icon"><path d={person} fill="currentColor" />{extra[mode] && <path d={extra[mode]} fill="none" stroke="currentColor" strokeWidth="1.600" strokeLinecap="round" strokeDasharray={mode === 'Transparency' ? '0.1 3' : undefined} />}</svg>
);

function useDevice() {
  const [s, setS] = useState<State>();
  const [audio, setAudio] = useState<Audio>();
  const [link, setLink] = useState<Link>();
  useEffect(() => {
    let live = true;
    const tick = () => {
      call<State>('get_state').then(v => live && v && setS(v));
      call<Audio>('audio_state').then(v => live && v && setAudio(v));
      call<Link>('link_status').then(v => live && v && setLink(v));
    };
    tick();
    const t = setInterval(tick, 700);
    const unlisten = listen('link', tick);
    return () => { live = false; clearInterval(t); unlisten.then(f => f()); };
  }, []);
  return { s, audio, setAudio, link };
}

const outlines: Record<Model['form'], string> = {
  earbuds: 'M30 22a10 10 0 100 20c4 0 6-2 6-2v24a3 3 0 006 0V32c0-6-5-10-12-10zM66 22a10 10 0 110 20c-4 0-6-2-6-2v24a3 3 0 01-6 0V32c0-6 5-10 12-10z',
  in_ear_pro: 'M31 20c-8 0-13 5-13 11s5 11 11 11l7-2v23a3 3 0 006 0V31c0-7-5-11-11-11zM18 27c-5 0-5 9 0 9M65 20c8 0 13 5 13 11s-5 11-11 11l-7-2v23a3 3 0 01-6 0V31c0-7 5-11 11-11zM78 27c5 0 5 9 0 9',
  over_ear: 'M22 48V40a26 26 0 0152 0v8M16 48h12a4 4 0 014 4v20a4 4 0 01-4 4h-6a8 8 0 01-8-8V52a4 4 0 012-4zM80 48H68a4 4 0 00-4 4v20a4 4 0 004 4h6a8 8 0 008-8V52a4 4 0 00-2-4z',
  unknown: 'M20 48h8l5-12 8 24 8-32 8 28 5-8h14',
};
const caseOutline = 'M20 40a14 14 0 0114-14h28a14 14 0 0114 14v18a14 14 0 01-14 14H34a14 14 0 01-14-14zM20 44h56M48 52v.1';
const Placeholder = ({ form, part, file }: { form: Model['form']; part: string; file: string }) => <svg viewBox="0 0 96 96" className={`shape ${file}`} aria-hidden="true"><path d={part === 'case' ? caseOutline : outlines[form]} /></svg>;

/** Never falls back to another model's artwork. */
function Product({ part, model, className }: { part: string; model?: Model; className: string }) {
  if (!model?.asset) return <Placeholder form={model?.form ?? 'unknown'} part={part} file={className} />;
  const src = `/models/${model.asset}_${part}.png`;
  return <Picture key={src} src={src} form={model.form} part={part} file={className} />;
}

function Picture({ src, form, part, file }: { src: string; form: Model['form']; part: string; file: string }) {
  const [missing, setMissing] = useState(false);
  return missing ? <Placeholder form={form} part={part} file={file} /> : <img className={`product ${file}`} src={src} alt="" onError={() => setMissing(true)} />;
}

const single = (m?: Model) => m?.separateBuds === false;

/** Large popup still artwork: the buds, plus the case for models that have one. An unknown model gets the neutral wave only. */
const Art = ({ model, prefix }: { model?: Model; prefix: string }) => <><Product part="buds" className={`${prefix}-buds`} model={model} />{model?.asset && model.caseBattery && <Product part="case" className={`${prefix}-case`} model={model} />}</>;

function Hero({ s }: { s?: State }) {
  if (!s?.connected) return (
    <div className="hero stack">
      <div className="visual idle"><svg viewBox="0 0 96 64" aria-hidden="true"><circle cx="48" cy="32" r="30" /><circle cx="48" cy="32" r="21" /><path d="M36 32h5l3-7 5 14 4-10 2 3h5" /></svg><b>No AirPods Connected</b><small>Open your case or connect via Bluetooth</small></div>
      <div className="levels"><Ring value={null} /><Ring value={null} /></div>
    </div>
  );
  const { model } = s, l = s.left.battery, r = s.right.battery;
  if (model.form === 'over_ear') return (
    <div className="hero stack" key={model.id}>
      <div className="visual"><Product part="buds" className="buds-pair" model={model} /></div>
      <div className="levels"><Ring value={l ?? r} /></div>
    </div>
  );
  // One row, one ring for both buds: it shows the lower one, and hovering it gives each side.
  const low = l != null && r != null ? Math.min(l, r) : l ?? r;
  return (
    <div className="hero row-art" key={model.id}>
      <Product part="buds" className="buds-pair" model={model} />
      <Ring value={low} title={l != null && r != null && l !== r ? `L: ${l}% \u2022 R: ${r}%` : undefined} />
      <Product part="case" className="case-closed" model={model} />
      <Ring value={s.caseBattery} />
    </div>
  );
}

const Glyph = ({ d }: { d: string }) => <svg viewBox="0 0 24 24" className="glyph"><path d={d} fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const power = 'M12 4v8M7.5 6.5a7.5 7.5 0 109 0';
const buds = 'M8 4a3 3 0 100 6 3 3 0 000-6zm1 6v10M16 4a3 3 0 100 6 3 3 0 000-6zm-1 6v10';
const box = 'M5 9a4 4 0 014-4h6a4 4 0 014 4v6a4 4 0 01-4 4H9a4 4 0 01-4-4zM5 10h14M12 14v.1';
const navIcons: Record<string, string> = {
  'Audio & Routing': 'M4 17v-5a8 8 0 0116 0v5M4 14h3v6H6a2 2 0 01-2-2zM20 14h-3v6h1a2 2 0 002-2z',
  'Controls & Gestures': 'M9 12V5a1.5 1.5 0 013 0v6l5 1a2 2 0 012 2l-1 6h-7l-5-6a1.5 1.5 0 012-2z',
  Accessibility: 'M12 2a10 10 0 100 20 10 10 0 000-20zM12 7v.1M7 10h10M12 10v4l-2 4M12 14l2 4',
  Battery: 'M3 8h15v8H3zM21 11v2M6 11v2M9 11v2M12 11v2',
};

/** Every window shares localStorage, so the choice applies to all of them. */
const applyTheme = () => {
  const root = document.documentElement, solid = localStorage.getItem('solid') !== '0';
  root.classList.toggle('solid', solid);
  // Only windows that the surface fills edge to edge can be blurred.
  if (['main', 'flyout', 'pair'].includes(label)) call<boolean>('set_glass', { on: !solid }).then(v => root.classList.toggle('frosted', !!v));
};
window.addEventListener('storage', applyTheme);

/** Fade used by the mode HUD and the compact popup. Kept in script so no class change can cut it short. */
const fadeOut = (el: HTMLElement) => el.animate([{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateY(-4px) scale(.96)' }], { duration: 200, easing: 'ease-in', fill: 'forwards' });

const native = CSS.supports('corner-shape', 'squircle');

/** Same curve as CSS `corner-shape: squircle` (superellipse, n = 4). */
function outline(w: number, h: number, r: number, inset: number) {
  const points: string[] = [], W = w - inset * 2, H = h - inset * 2, R = Math.min(r - inset, W / 2, H / 2);
  const corner = (at: (c: number, s: number) => [number, number]) => {
    for (let i = 0; i <= 16; i++) {
      const t = (i / 16) * Math.PI / 2;
      const [x, y] = at(Math.sqrt(Math.max(0, Math.cos(t))), Math.sqrt(Math.sin(t)));
      points.push(`${(x + inset).toFixed(2)} ${(y + inset).toFixed(2)}`);
    }
  };
  corner((c, s) => [W - R + R * s, R - R * c]);
  corner((c, s) => [W - R + R * c, H - R + R * s]);
  corner((c, s) => [R - R * s, H - R + R * c]);
  corner((c, s) => [R - R * c, R - R * s]);
  return `M${points.join('L')}Z`;
}

/** Keeps a surface squircled: native where supported, otherwise an SVG mask and rim that follow its size. */
function useSquircle(radius: number) {
  const [el, ref] = useState<HTMLDivElement | null>(null);
  useEffect(() => {
    if (!el) return;
    const rim = document.createElement('div');
    rim.className = 'rim';
    if (!native) { el.appendChild(rim); el.classList.add('masked'); }
    let live = true;
    const draw = async () => {
      const max = label === 'main' && !!(await getCurrentWindow().isMaximized().catch(() => false));
      if (!live) return;
      el.classList.toggle('max', max);
      if (native) return;
      // Frosted windows are rounded by DWM, so the mask steps aside.
      const flat = max || document.documentElement.classList.contains('frosted');
      el.classList.toggle('masked', !flat);
      const w = el.offsetWidth, h = el.offsetHeight;
      const svg = (body: string) => `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${body}</svg>`;
      el.style.maskImage = flat ? 'none' : `url("data:image/svg+xml,${encodeURIComponent(svg(`<path d="${outline(w, h, radius, 0)}"/>`))}")`;
      rim.innerHTML = flat ? '' : svg(`<linearGradient id="rim" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#fff" stop-opacity=".34"/><stop offset=".12" stop-color="#fff" stop-opacity=".16"/><stop offset=".9" stop-color="#fff" stop-opacity=".16"/><stop offset="1" stop-color="#fff" stop-opacity=".1"/></linearGradient><path d="${outline(w, h, radius, .5)}" fill="none" stroke="url(#rim)"/>`);
    };
    const observer = new ResizeObserver(draw);
    observer.observe(el);
    const theme = new MutationObserver(draw);
    theme.observe(document.documentElement, { attributeFilter: ['class'] });
    return () => { live = false; theme.disconnect(); observer.disconnect(); rim.remove(); };
  }, [el, radius]);
  return ref;
}

const Ring = ({ value, label, icon, title }: { value: number | null | undefined; label?: string; icon?: string; title?: string }) => (
  <div className="ring" title={title ?? (value == null ? undefined : `${value}%`)}>
    <svg viewBox="0 0 54 54"><circle cx="27" cy="27" r="24" />{value != null && <circle cx="27" cy="27" r="24" pathLength={100} className={value <= 20 ? 'low' : 'good'} strokeDasharray={`${value} 100`} />}</svg>
    {icon ? <Glyph d={icon} /> : <b>{value == null ? '—' : `${value}%`}</b>}{label && <small>{label}</small>}
  </div>
);

function LinkButton({ link }: { link?: Link }) {
  if (!link || link.action === 'none') return null;
  const cut = link.action === 'disconnect';
  return (
    <button className={cut ? 'linkbtn cut' : 'linkbtn'} disabled={link.busy} aria-busy={link.busy} onClick={() => cut ? call('disconnect') : call('set_link', { connect: true })}>
      <Glyph d={power} />{cut ? 'Disconnect' : 'Connect'}
    </button>
  );
}

function Modes({ s, compact }: { s?: State; compact?: boolean }) {
  const unknown = !s?.connected || s.model.id === 'unknown';
  const list = [...(localStorage.getItem('showOff') === '1' ? ['Off'] : []), 'Transparency', ...(unknown || s.model.adaptive ? ['Adaptive'] : []), 'NoiseCancellation'].filter(x => unknown || x !== 'Transparency' || s.model.transparency);
  if (!unknown && !s.model.anc) return null;
  const at = list.indexOf(s?.mode ?? '');
  return (
    <div className={compact ? 'modes compact' : 'modes'}>
      {at >= 0 && <i style={{ width: `calc((100% - 8px) / ${list.length})`, transform: `translateX(${at * 100}%)` }} />}
      {list.map((m, i) => <button key={m} title={names[m]} className={i === at ? 'on' : ''} disabled={!s?.connected} onClick={() => send('setMode', m)}><Icon mode={m} />{!compact && <span>{names[m]}</span>}</button>)}
    </div>
  );
}

const Row = ({ label, note, children, onClick, icon }: { icon?: string; label: string; note?: string; children?: ReactNode; onClick?: () => void }) => (
  <div className={onClick ? 'row link' : 'row'} onClick={onClick}>{icon && <Glyph d={icon} />}<span className="grow">{label}{note && <small>{note}</small>}</span>{children}</div>
);
const Switch = ({ on, off, set }: { on: boolean; off?: boolean; set: (v: boolean) => void }) => <button role="switch" aria-checked={on} disabled={off} className="switch" onClick={() => set(!on)} />;
const Card = ({ children }: { children: ReactNode }) => <div className="card">{children}</div>;

type UpdateInfo = { status: 'up_to_date' | 'update_available' | 'no_releases' | 'rate_limited' | 'offline' | 'error'; current_version: string; latest_version: string | null; release_url: string | null; published_at: string | null };

const download = (info: UpdateInfo) => info.release_url && call('open_release', { url: info.release_url });

/** Lives in the main window only, so the banner and App Settings share one answer. */
function useUpdate() {
  const [info, setInfo] = useState<UpdateInfo>();
  const [result, setResult] = useState<UpdateInfo>();
  const [dismissed, setDismissed] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const manual = useRef(false);
  useEffect(() => {
    const timer = window.setTimeout(async () => {
      const found = await call<UpdateInfo | null>('check_for_updates', { manual: false });
      const config = await call<{ dismissed_update_version: string | null }>('get_config');
      setDismissed(config?.dismissed_update_version ?? null);
      // A manual check made in the meantime is newer than this one.
      if (found && !manual.current) setInfo(found);
    }, 4000);
    return () => clearTimeout(timer);
  }, []);
  const check = async () => {
    manual.current = true;
    setChecking(true);
    const found = await call<UpdateInfo>('check_for_updates', { manual: true });
    setResult(found ?? { status: 'error', current_version: '', latest_version: null, release_url: null, published_at: null });
    if (found && ['up_to_date', 'update_available', 'no_releases'].includes(found.status)) setInfo(found);
    setChecking(false);
  };
  const banner = info?.status === 'update_available' && info.latest_version !== dismissed ? info : undefined;
  const dismiss = () => {
    if (!banner?.latest_version) return;
    setDismissed(banner.latest_version);
    call('dismiss_update', { version: banner.latest_version });
  };
  return { result, checking, check, banner, dismiss };
}

function UpdateRow({ update }: { update: ReturnType<typeof useUpdate> }) {
  const [version, setVersion] = useState('');
  useEffect(() => { getVersion().then(setVersion); }, []);
  const { result, checking, check } = update;
  const text = checking ? 'Checking…' : result && {
    up_to_date: 'You\u2019re up to date',
    update_available: `Update available: v${result.latest_version}`,
    no_releases: 'No releases published yet',
    rate_limited: 'Rate limit reached — try later',
    offline: 'Couldn\u2019t reach GitHub',
    error: 'Update check failed — try later',
  }[result.status];
  return (
    <div className="row" role="status">
      <span className="grow">NativePods {version && `v${version}`}{text && <small>{text}</small>}</span>
      {!checking && result?.status === 'update_available' && <button className="pillbtn small" onClick={() => download(result)}>Download</button>}
      <button className="pillbtn small" disabled={checking} onClick={check}>Check for Updates</button>
    </div>
  );
}

function Page({ page, s, audio, update }: { page: string; s?: State; audio?: Audio; update: ReturnType<typeof useUpdate> }) {
  const [cap, setCap] = useState<{ volume_cap_enabled: boolean; volume_cap: number; [key: string]: number | boolean }>();
  const [guard, setGuard] = useState(localStorage.getItem('micGuard') ?? '');
  const [gestures, setGestures] = useState(localStorage.getItem('gestures') === '1');
  const [showOff, setShowOff] = useState(localStorage.getItem('showOff') === '1');
  const [solid, setSolid] = useState(localStorage.getItem('solid') !== '0');
  useEffect(() => { call<typeof cap>('get_config').then(setCap); }, []);
  const [lat, setLat] = useState<[boolean, string]>([false, 'Inactive']);
  useEffect(() => { const t = () => call<[boolean, string]>('low_latency').then(v => v && setLat(v)); t(); const i = setInterval(t, 1000); return () => clearInterval(i); }, []);
  const off = !s?.connected;
  const get = (id: number) => s?.controls?.[id];
  const set = (id: number, v: number) => send('control', [id, v]);
  const toggle = (label: string, id: number) => <Row label={label}><Switch on={get(id) === 1} off={off} set={v => set(id, v ? 1 : 2)} /></Row>;
  const choice = (label: string, id: number, options: string[]) => <Row label={label}><select disabled={off} value={get(id) ?? ''} onChange={e => set(id, +e.target.value)}><option value="" disabled>—</option>{options.map((o, i) => <option key={o} value={i}>{o}</option>)}</select></Row>;
  const slide = (label: string, id: number) => <Row label={label}><input type="range" key={get(id)} defaultValue={get(id) ?? 50} disabled={off} onPointerUp={e => set(id, +e.currentTarget.value)} /></Row>;
  const saveCap = (enabled: boolean, value: number) => { setCap({ volume_cap_enabled: enabled, volume_cap: value }); call('set_cap', { enabled, cap: value }); };

  const option = (name: string, value: number) => { setCap(c => c && { ...c, [name]: value }); call('set_option', { name, value }); };
  const flag = (label: string, name: string) => <Row label={label}><Switch on={!!cap?.[name]} off={!cap} set={v => option(name, v ? 1 : 0)} /></Row>;
  const pick = (label: string, name: string, options: [number, string][]) => <Row label={label}><select value={Number(cap?.[name] ?? options[0][0])} onChange={e => option(name, +e.target.value)}>{options.map(([v, t]) => <option key={v} value={v}>{t}</option>)}</select></Row>;

  if (page === 'Audio & Routing') return <>
    <Card>{flag('Automatic Ear Detection', 'auto_pause')}{flag('Smart Auto-Resume', 'auto_resume')}{flag('Micro Fade', 'micro_fade')}<Row label="Balance"><input type="range" defaultValue={50} onPointerUp={e => call('set_balance', { value: +e.currentTarget.value })} /></Row></Card>
    <Card>{audio?.outputs.length === 0 ? <Row label="No output devices found" /> : audio?.outputs.map(d => <Row key={d.id} label={d.name} onClick={() => call('set_device', { id: d.id })}>{d.active && <b>✓</b>}</Row>) ?? <Row label="Loading outputs…" />}</Card>
    <Card>
      <Row label="Low Latency Mode" note={`Reduces wireless audio delay; increases battery drain. ${lat[1]}`}><Switch on={lat[0]} set={v => { setLat([v, lat[1]]); call('set_low_latency', { enabled: v }); }} /></Row>
      <Row label="Safe Volume Cap"><Switch on={!!cap?.volume_cap_enabled} off={!cap} set={v => saveCap(v, cap!.volume_cap)} /></Row>
      {cap?.volume_cap_enabled && <Row label={`Maximum ${cap.volume_cap}%`}><input type="range" min="10" value={cap.volume_cap} onChange={e => saveCap(true, +e.target.value)} /></Row>}
      <Row label="Mic Guard"><select value={guard} onChange={e => { setGuard(e.target.value); localStorage.setItem('micGuard', e.target.value); call('set_mic_guard', { id: e.target.value || null }); }}><option value="">Off</option>{audio?.inputs.filter(d => !/airpods/i.test(d.name)).map(d => <option key={d.id} value={d.id}>{d.name}</option>)}</select></Row>
      <Row label="No sound or muffled audio?"><button onClick={() => call('fix_audio')}>Fix Audio</button></Row>
    </Card>
    <Card>
      <Row label="Conversation Awareness"><Switch on={!!s?.conversation} off={off} set={v => send('setConversation', v)} /></Row>
      {toggle('Personalized Volume', 0x26)}{slide('Adaptive Audio', 0x2e)}{choice('Microphone', 1, ['Automatic', 'Right', 'Left'])}
      <Row label="Show Off Mode"><Switch on={showOff} set={v => { setShowOff(v); localStorage.setItem('showOff', v ? '1' : '0'); if (!off) set(0x34, v ? 1 : 2); }} /></Row>
    </Card>
  </>;
  if (page === 'Controls & Gestures') {
    const cycle = get(0x1a) ?? 0;
    return <Card>
      {[['Off', 1], ['Transparency', 4], ['Adaptive', 8], ['NoiseCancellation', 2]].map(([m, bit]) => { const next = cycle ^ +bit; return <Row key={m} label={`Press and hold cycles ${names[m]}`}><Switch on={!!(cycle & +bit)} off={off || next.toString(2).split('1').length < 3} set={() => set(0x1a, next)} /></Row>; })}
      {toggle('Volume Swipe', 0x25)}
      <Row label="Head Gestures (beta)" note="Nod: play/pause. Shake: next track."><Switch on={gestures} set={v => { setGestures(v); localStorage.setItem('gestures', v ? '1' : '0'); send('headGestures', v); }} /></Row>
    </Card>;
  }
  if (page === 'Accessibility') return <Card>{toggle('Noise Cancellation with One AirPod', 0x1b)}{slide('Tone Volume', 0x1f)}{choice('Press Speed', 0x17, ['Default', 'Slower', 'Slowest'])}{choice('Hold Duration', 0x18, ['Default', 'Slower', 'Slowest'])}{choice('Swipe Duration', 0x23, ['Default', 'Longer', 'Longest'])}</Card>;
  if (page === 'Battery') return <><div className="hero">{s?.connected && single(s.model) ? <Ring value={s.left.battery ?? s.right.battery} label="Battery" /> : <><Ring value={s?.left.battery} label="Left" /><Ring value={s?.right.battery} label="Right" /><Ring value={s?.caseBattery} label="Case" /></>}</div><Card>{(s?.connected && single(s.model) ? ['Headphones'] : ['Left', 'Right', 'Case']).map((part, i) => <Row key={part} label={part}><em>{!s?.connected ? '—' : [s.charging?.[i] ? '⚡ Charging' : '', i === 2 || single(s.model) ? '' : (i ? s.right : s.left).inEar ? 'In Ear' : single(s.model) ? '' : s.inCase?.[i] ? 'In Case' : 'Out of Case'].filter(Boolean).join(' · ') || 'Not charging'}</em></Row>)}</Card><Card>{pick('Low Battery Alert', 'low_toast', [[20, '20%'], [10, '10%'], [5, '5%'], [0, 'Off']])}</Card></>;
  return <><Card>
    <Row label="Appearance"><select value={solid ? '1' : '0'} onChange={e => { setSolid(e.target.value === '1'); localStorage.setItem('solid', e.target.value); call('set_option', { name: 'solid', value: +e.target.value }); applyTheme(); }}><option value="0">Glass</option><option value="1">Solid</option></select></Row>
    {pick('Connected Popup Style', 'popup_compact', [[1, 'Compact'], [0, 'Large']])}
    {flag('Connection Popup', 'popup_enabled')}<Row label="Popup Preview"><button onClick={() => call('test_popup')}>Test Popup</button></Row>
    {pick('HUD Position', 'hud_position', [[0, 'Top Center'], [1, 'Top Left'], [2, 'Top Right']])}
    <Row label="Cycle Modes Hotkey"><em>Ctrl + Alt + N</em></Row>
    <Row label="Listening Mode HUD"><button onClick={() => call('test_hud')}>Test Mode HUD</button><button onClick={() => call('preview_hud')}>Preview Mode Cycle</button></Row>
    <Row label="Driver" note="Opens official instructions; installing needs Administrator."><button onClick={() => call('open_driver_setup')}>Install MagicAAP Driver</button></Row>
    <Row label="Model"><em>{s?.connected && s.model.id !== 'unknown' ? s.model.name : 'Not detected'}</em></Row>
    <Row label="Diagnostics" note={s?.status}><button onClick={() => call('open_log')}>Open Log File</button><button onClick={() => call<string>('diagnostics').then(t => navigator.clipboard.writeText(t ?? ''))}>Copy Report</button></Row>
  </Card><Card><UpdateRow update={update} /></Card></>;
}

class Boundary extends Component<{ back: () => void; children: ReactNode }, { error?: string }> {
  state: { error?: string } = {};
  static getDerivedStateFromError(e: Error) { return { error: e.message }; }
  render() {
    return this.state.error ? <Card><Row label={this.state.error}><button onClick={() => this.setState({ error: undefined })}>Retry</button><button onClick={this.props.back}>Back</button></Row></Card> : this.props.children;
  }
}

function Volume({ audio, setAudio }: { audio?: Audio; setAudio: (a: Audio) => void }) {
  const v = audio?.volume ?? 0;
  return (
    <div className="volume"><Glyph d="M5 10h3l4-4v12l-4-4H5zM16 10a3 3 0 010 4" /><input type="range" aria-label="Volume" value={v} style={{ '--v': `${v}%` } as React.CSSProperties} onChange={e => { if (audio) setAudio({ ...audio, volume: +e.target.value }); call('set_volume', { value: +e.target.value }); }} /><Glyph d="M3 10h3l4-4v12l-4-4H3zM14 9a4 4 0 010 6M17 6a8 8 0 010 12" /></div>
  );
}

function Onboarding({ paired, done }: { paired: boolean; done: () => void }) {
  const [step, setStep] = useState(0);
  const [searched, setSearched] = useState(false);
  const [autostart, setAutostart] = useState<boolean>();
  useEffect(() => {
    call<boolean>('get_autostart').then(setAutostart);
    const escape = (e: KeyboardEvent) => e.key === 'Escape' && done();
    window.addEventListener('keydown', escape);
    return () => window.removeEventListener('keydown', escape);
  }, []);
  return (
    <div className="onboarding">
      <button className="round x" aria-label="Skip setup" onClick={done}>×</button>
      <section key={step}>
        {step === 0 && <>
          <img src={appIcon} alt="" />
          <h1>Welcome to NativePods</h1>
          <p>Battery, noise control and more for your AirPods on Windows.</p>
          <button className="pillbtn" onClick={() => setStep(1)}>Continue</button>
        </>}
        {step === 1 && <>
          <Glyph d={buds} />
          <h1>Connect Your AirPods</h1>
          <p>Keep the lid open and hold the back button until the light flashes white (AirPods 4: double-tap the front).</p>
          {paired ? <button className="pillbtn" onClick={() => setStep(2)}>Continue</button> : <>
            <button className="pillbtn" onClick={() => { setSearched(true); call('open_pairing'); }}>Find AirPods</button>
            <button className="skip" onClick={() => setStep(2)}>{searched ? 'Continue' : 'Skip for now'}</button>
          </>}
        </>}
        {step === 2 && <>
          <h1>Ready to Go</h1>
          <p>Click the tray icon anytime for battery & ANC controls</p>
          {autostart !== undefined && <div className="card"><Row label="Start with Windows"><Switch on={autostart} set={v => { setAutostart(v); call('set_autostart', { enabled: v }).then(() => call<boolean>('get_autostart').then(setAutostart)); }} /></Row></div>}
          <button className="pillbtn" onClick={done}>Get Started</button>
        </>}
      </section>
      <div className="dots" aria-label={`Step ${step + 1} of 3`}>{[0, 1, 2].map(i => <i key={i} className={i === step ? 'on' : ''} />)}</div>
    </div>
  );
}

function Main() {
  const { s, audio, setAudio, link } = useDevice();
  const [page, setPage] = useState('');
  const [onboarding, setOnboarding] = useState<boolean>();
  const finish = () => { setOnboarding(false); call('set_option', { name: 'onboarding_completed', value: 1 }); };
  useEffect(() => {
    call<{ onboarding_completed: boolean; solid: boolean }>('get_config').then(c => {
      setOnboarding(c?.onboarding_completed === false);
      // The settings file decides the appearance; localStorage mirrors it for the other windows.
      if (c) { localStorage.setItem('solid', c.solid ? '1' : '0'); applyTheme(); }
    });
    const id = localStorage.getItem('micGuard');
    call('set_mic_guard', { id: id || null });
    if (localStorage.getItem('gestures') === '1') send('headGestures', true);
  }, []);
  const name = s?.connected ? s.model.name : '—';
  const surface = useSquircle(32);
  const update = useUpdate();
  const banner = onboarding === false ? update.banner : undefined;
  return (
    <div ref={surface} className="window">
      <header data-tauri-drag-region><Glyph d={buds} /><span data-tauri-drag-region>NativePods</span>{banner && <div className="update-strip" role="status"><i /><span className="grow">v{banner.latest_version} available</span><button className="pillbtn small" onClick={() => download(banner)}>Download</button><button className="update-close" aria-label="Dismiss update" onClick={update.dismiss}>×</button></div>}{[['minimize', '—'], ['maximize', '□'], ['close', '×']].map(([a, t]) => <button key={a} onClick={() => call('window_action', { action: a })}>{t}</button>)}</header>
      {onboarding ? <Onboarding paired={!!s?.connected} done={finish} /> : onboarding === false && <><nav><button className="round" disabled={!page} onClick={() => setPage('')}>‹</button><b>{page}</b><button className="round" title="App Settings" onClick={() => setPage('App Settings')}>⚙︎</button></nav>
      <main key={page}>
        <Boundary back={() => setPage('')}>
          {page ? <Page page={page} s={s} audio={audio} update={update} /> : <>
            <Hero s={s} />
            <Card><Row label="Name"><em>{name}</em></Row>{link && link.action !== 'none' && <div className="row"><span className={link.error ? 'grow linkerror' : 'grow'} role="status">{link.error ?? 'Connection'}</span><LinkButton link={link} /></div>}</Card>
            <div className="card block"><h2>Listening Mode</h2><Modes s={s} /></div>
            <div className="card inline"><h2>Volume</h2><Volume audio={audio} setAudio={setAudio} /></div>
            <Card>{['Audio & Routing', 'Controls & Gestures', 'Accessibility', 'Battery'].map(p => <Row key={p} label={p} icon={navIcons[p]} onClick={() => setPage(p)}><em>›</em></Row>)}</Card>
            <footer>{s?.status ?? 'Waiting for AirPods…'}</footer>
          </>}
        </Boundary>
      </main></>}
    </div>
  );
}

function Flyout() {
  const { s, link } = useDevice();
  const surface = useSquircle(28);
  return (
    <div ref={surface} className="flyout">
      <div className="quick"><button className="batteries" onClick={() => call('open_main')}>{!s?.connected ? <span className="offline">Not Connected<small>—</small></span> : [[s.left.battery ?? s.right.battery, single(s.model) ? navIcons['Audio & Routing'] : buds], ...(s.model.caseBattery ? [[s.caseBattery, box]] : [])].map(([v, d], i) => <Ring key={i} value={v as number | null} icon={d as string} label={v == null ? '—' : `${v}%`} />)}</button>
      <hr /><Modes s={s} compact /></div>
      <div className="actions">
        {link?.error ? <span className="linkerror" role="status">{link.error}</span> : <button className="pillbtn small" onClick={() => call('open_pairing')}>Find AirPods</button>}
        <LinkButton link={link} />
      </div>
    </div>
  );
}

type PopupData = { model: Model; name: string; left: number | null; right: number | null; case_level: number | null };

function Popup() {
  const [p, setP] = useState<PopupData>();
  const [leaving, setLeaving] = useState(false);
  const timers = useRef<number[]>([]);
  const surface = useSquircle(32);
  const [compact, setCompact] = useState<boolean>();
  const capsule = useRef<HTMLDivElement>(null), fade = useRef<Animation>();
  const clear = () => { timers.current.forEach(clearTimeout); timers.current = []; };
  useEffect(() => {
    let live = true;
    const show = () => {
      clear();
      applyTheme();
      fade.current?.cancel();
      setLeaving(false);
      Promise.all([call<PopupData>('get_popup'), call<{ popup_compact: boolean }>('get_config')]).then(([v, config]) => {
        if (!live) return;
        if (v) setP(v);
        setCompact(!!config?.popup_compact);
        clear();
        timers.current.push(window.setTimeout(() => {
          if (capsule.current) fade.current = fadeOut(capsule.current); else setLeaving(true);
          timers.current.push(window.setTimeout(() => call('close_popup'), 280));
        }, 2500));
      });
    };
    show();
    const unlisten = listen('popup', show);
    return () => { live = false; clear(); unlisten.then(f => f()); };
  }, []);
  const [still, setStill] = useState('');
  const asset = p?.model.asset;
  const animated = !!asset && still !== asset;
  const one = single(p?.model);
  const pct = (v?: number | null) => (v == null ? '—' : `~${v}%`);
  if (compact === undefined) return null;
  if (compact) {
    const l = p?.left, r = p?.right;
    const split = !one && l != null && r != null && Math.abs(l - r) > 10;
    return (
      <div ref={capsule} className="pill on toast" role="status">
        <div className="toast-art"><Product part="buds" className="toast-buds" model={p?.model} /></div>
        <div className="toast-text"><b>Connected</b><small>{p?.name ?? 'AirPods'}</small></div>
        {split ? <><Ring value={l} label="L" /><Ring value={r} label="R" /></> : <Ring value={l ?? r} />}
      </div>
    );
  }
  return (
    <div ref={surface} className={leaving ? 'popup banner leaving' : 'popup banner'}>
      <button className="round x" onClick={() => { clear(); call('close_popup'); }}>×</button>
      <h1>{p?.name ?? 'AirPods'}</h1>
      {animated ? <video className="stage" key={asset} src={`/models/${asset}.mp4`} autoPlay muted loop playsInline onError={() => setStill(asset!)} /> : <div className="stage"><Art model={p?.model} prefix="stage" /></div>}
      <p>{one ? `Battery: ${pct(p?.left ?? p?.right)}` : `L: ${pct(p?.left)} • R: ${pct(p?.right)} • Case: ${pct(p?.case_level)}`}</p>
      <div className="connected">Connected</div>
    </div>
  );
}

type PairState = { auto: boolean; scanning: boolean; pairing: boolean; failed: boolean; paired: { id: string; name: string }[]; found: { id: string; name: string }[] };

function Pair() {
  const [p, setP] = useState<PairState>();
  const [done, setDone] = useState(false);
  const before = useRef<string[] | undefined>(undefined);
  const surface = useSquircle(32);
  useEffect(() => {
    call('pair_scan');
    const tick = () => call<PairState>('pair_status').then(v => {
      if (!v) return;
      setP(v);
      // Also catches pairing done in Windows Settings.
      if (before.current && v.paired.some(d => !before.current!.includes(d.id))) setDone(true);
      before.current ??= v.paired.map(d => d.id);
    });
    tick();
    const t = setInterval(tick, 500);
    return () => clearInterval(t);
  }, []);
  useEffect(() => { if (!done) return; const t = setTimeout(() => call('close_popup'), 1500); return () => clearTimeout(t); }, [done]);
  const fallback = !!p && !done && !p.pairing && (p.failed || (!p.scanning && p.found.length === 0));
  return (
    <div ref={surface} className="popup pair">
      <button className="round x" onClick={() => call('close_popup')}>×</button>
      <h1>{p?.auto ? 'AirPods found' : 'Find AirPods'}</h1>
      <p>Keep the lid open and hold the back button until the light flashes white (AirPods 4: double-tap the front of the case).</p>
      <div className="list">
        {p?.found.map(d => <Row key={d.id} label={d.name}><button className="pillbtn small" disabled={p.pairing || done} onClick={() => call('pair_device', { id: d.id })}>Pair</button></Row>)}
        {p?.paired.map(d => <Row key={d.id} label={d.name} note="Paired"><button className="pillbtn small" onClick={() => call('set_link', { connect: true })}>Connect</button></Row>)}
      </div>
      <p role="status">{done ? 'Paired' : p?.pairing ? 'Pairing…' : p?.failed ? 'Pairing failed' : p?.scanning ? 'Searching…' : p?.found.length ? '' : 'No new AirPods found'}</p>
      {fallback && <button className="pillbtn" onClick={() => call('open_bluetooth_settings')}>Open Bluetooth settings</button>}
      {p && !p.scanning && !p.pairing && !done && <button className="pillbtn" onClick={() => call('pair_scan')}>Search again</button>}
    </div>
  );
}

function Hud() {
  const [view, setView] = useState({ text: '', mode: 'Off', on: false });
  const timer = useRef(0), text = useRef<HTMLSpanElement>(null);
  const [width, setWidth] = useState<number>();
  const pill = useRef<HTMLDivElement>(null), shown = useRef(false), fade = useRef<Animation>();
  useEffect(() => { if (text.current) setWidth(text.current.offsetWidth + 72); }, [view.text]);
  useEffect(() => {
    const unlisten = listen<[string, number]>('hud', ({ payload: [text, id] }) => {
      clearTimeout(timer.current);
      applyTheme();
      const el = pill.current!;
      const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
      const out = fade.current;
      fade.current = undefined;
      if (out && shown.current) {
        // Caught mid-fade: glide back from wherever it is.
        const { opacity, transform } = getComputedStyle(el);
        out.cancel();
        el.animate([{ opacity, transform }, { opacity: 1, transform: 'none' }], { duration: 180, easing: 'ease-out' });
      } else {
        out?.cancel();
        // Already visible: wobble in place instead of replaying the entrance.
        if (shown.current && !still) el.animate({ transform: ['scale(1)', 'scale(1.1,.88)', 'scale(.95,1.07)', 'scale(1)'] }, { duration: 420, easing: 'ease-out' });
      }
      shown.current = true;
      const mode = Object.keys(names).find(k => names[k] === text) ?? 'Off';
      requestAnimationFrame(() => requestAnimationFrame(() => setView({ text, mode, on: true })));
      timer.current = window.setTimeout(() => {
        const animation = fade.current = fadeOut(el);
        animation.onfinish = () => {
          shown.current = false;
          setView(v => ({ ...v, on: false }));
          // Let the last transparent frame reach the screen before the window is hidden.
          timer.current = window.setTimeout(() => call('hud_hide', { seq: id }), 80);
        };
      }, 1700);
    });
    return () => { unlisten.then(f => f()); };
  }, []);
  return (
    <div ref={pill} style={{ width }} className={view.on ? 'pill on' : 'pill'}>
      <Icon key={`icon-${view.mode}`} mode={view.mode} /><span key={`text-${view.text}`} ref={text}>{view.text}</span>
    </div>
  );
}

const label = getCurrentWindow().label;
document.documentElement.className = `w-${label}`;
applyTheme();
window.addEventListener('keydown', e => { if (e.key === 'Escape' && (label === 'popup' || label === 'flyout' || label === 'pair')) call('close_popup'); });
createRoot(document.getElementById('root')!).render(label === 'hud' ? <Hud /> : label === 'popup' ? <Popup /> : label === 'pair' ? <Pair /> : label === 'flyout' ? <Flyout /> : <Main />);
