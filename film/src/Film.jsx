import { AbsoluteFill, continueRender, delayRender, Easing, interpolate, staticFile, useCurrentFrame, useVideoConfig } from "remotion";
import data from "./data.json";
import { lanes, scenes, steps, slowest } from "./timing";

// The site's own colors (site/src/app/tokens.css), and its three faces.
const C = { ground: "oklch(15.56% 0.0132 205.11)", line: "oklch(26.53% 0.0179 202.07)", strong: "oklch(36.14% 0.022 205.18)", mute: "oklch(66.07% 0.0228 196.61)", text2: "oklch(77.02% 0.0177 196.79)", text: "oklch(95.48% 0.0086 188.11)", bone: "oklch(90% 0.035 82)", clay: "oklch(74% 0.105 50)", bar: "oklch(50% 0.02 200)" };
const MONO = "'Geist Mono'", SANS = "Geist", CUT = "Marcellus";
const wait = delayRender("fonts");
Promise.all([["Geist", "Geist-Latin.woff2", "100 900"], ["Geist Mono", "GeistMono-Latin.woff2", "100 900"], ["Marcellus", "Marcellus-Latin.woff2", "400"]]
  .map(([name, file, weight]) => new FontFace(name, `url(${staticFile(file)})`, { weight }).load().then((f) => document.fonts.add(f)))).then(() => continueRender(wait));

const ease = Easing.bezier(0.2, 0.7, 0.1, 1);
const on = (t, from, dur = 0.45) => interpolate(t, [from, from + dur], [0, 1], { extrapolateLeft: "clamp", extrapolateRight: "clamp", easing: ease });
const rise = (p, y = 26) => ({ opacity: p, transform: `translateY(${(1 - p) * y}px)` });

function Mark({ of, size, style }) {
  return (
    <svg viewBox={`0 0 ${data.side} ${data.side}`} width={size} height={size} style={{ overflow: "visible", display: "block", ...style }}>
      <path d={of.piece} fill={C.bone} />
      <path d={of.socket} fill={C.clay} />
    </svg>
  );
}
const Say = ({ children, style }) => <div style={{ fontFamily: CUT, fontSize: 124, lineHeight: 1.04, letterSpacing: "-0.01em", color: C.text, ...style }}>{children}</div>;

const HOLD = 0.5;
/** Someone changes a number and the logo is drawn again. */
function Logo({ t }) {
  const now = steps.findLast((s) => s.at <= t);
  const edit = steps.find((s) => s.at > t)?.line ?? null;
  const live = now.line && t - now.at < HOLD ? now.line : edit;
  return (
    <AbsoluteFill style={{ flexDirection: "row", alignItems: "center", padding: "0 130px" }}>
      <div style={{ width: 900 }}>
        <Say style={{ height: 260 }}>This logo<br />is a program.</Say>
        <div style={{ marginTop: 84, fontFamily: MONO, fontSize: 66, lineHeight: 1.62, color: C.text2 }}>
          {Object.entries(now.numbers).map(([name, n]) => (
            <div key={name} style={{ whiteSpace: "pre", color: live === name ? C.text : C.mute }}>
              <span style={{ opacity: 0.75 }}>let </span>{name}<span style={{ opacity: 0.75 }}>{" = "}</span>
              <span style={{ color: live === name ? C.clay : "inherit", borderBottom: `6px solid ${live === name ? C.clay : "transparent"}` }}>{n}</span>
            </div>
          ))}
        </div>
      </div>
      <Mark of={data.drawn[now.key]} size={760} style={{ marginLeft: "auto" }} />
    </AbsoluteFill>
  );
}

function Name({ t }) {
  return (
    <AbsoluteFill style={{ justifyContent: "center", padding: "0 130px" }}>
      <div style={{ display: "flex", alignItems: "center", gap: 64 }}>
        <Mark of={data.mark} size={250} />
        <div style={{ fontFamily: CUT, fontSize: 330, lineHeight: 1, letterSpacing: "-0.02em", color: C.text }}>tock</div>
      </div>
      <div style={{ ...rise(on(t, 0.5)), marginTop: 60, fontFamily: SANS, fontSize: 68, lineHeight: 1.25, letterSpacing: "-0.02em", color: C.text2 }}>A programming language<br />an AI redesigned for itself.</div>
    </AbsoluteFill>
  );
}

/** Five languages, one lane each. A lane fills in the time its language takes, so the fastest is home first. */
function Race({ t }) {
  const { go, work, done } = scenes.race, abs = t + scenes.race.at;
  const after = data.race.all.tock, before = data.before.geomean_us, better = on(t, work + 0.35, done - work - 0.35);
  const full = 1090, names = (l) => (l.length > 1 ? `${l.slice(0, -1).join(", ")} and ${l.at(-1)}` : l[0]);
  const ahead = data.race.languages.filter((l) => data.race.all[l.id] < after).sort((a, b) => data.race.all[a.id] - data.race.all[b.id]).map((l) => l.name);
  const tockNow = before + (after - before) * better;
  const order = [...lanes].sort((a, b) => a.us - b.us), then = [...lanes].map((l) => (l.id === "tock" ? { ...l, us: after } : l)).sort((a, b) => a.us - b.us);
  const says = [["Same 14 programs.", "Five languages."], ["An AI worked on", "tock’s compiler."], [`${names(ahead)}`, `${ahead.length > 1 ? "are" : "is"} still ahead.`]];
  const cues = [-1, work, scenes.race.ahead];
  return (
    <AbsoluteFill style={{ padding: "84px 130px 0" }}>
      <div style={{ position: "relative", height: 260 }}>
        {says.map((lines, i) => (
          <Say key={i} style={{ position: "absolute", ...(i ? rise(on(t, cues[i])) : {}), ...(cues[i + 1] && t > cues[i + 1] - 0.25 ? { opacity: 1 - on(t, cues[i + 1] - 0.25, 0.25) } : {}) }}>{lines[0]}<br />{lines[1]}</Say>
        ))}
        <Say style={{ position: "absolute", right: 0, textAlign: "right", color: C.clay, ...rise(on(t, done)), ...(t > scenes.race.ahead - 0.25 ? { opacity: 1 - on(t, scenes.race.ahead - 0.25, 0.25) } : {}) }}>{(before / after).toFixed(1)} times<br />as fast.</Say>
      </div>
      <div style={{ position: "relative", marginTop: 56, height: 560 }}>
        {lanes.map((l) => {
          const mine = l.id === "tock", us = mine ? tockNow : l.us;
          const y = interpolate(better, [0.35, 0.85], [order.findIndex((o) => o.id === l.id), then.findIndex((o) => o.id === l.id)], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });
          const p = interpolate(abs, [scenes.race.at + go, l.finish], [0, 1], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });
          return (
            <div key={l.id} style={{ position: "absolute", top: y * 104, left: 0, right: 0, zIndex: mine ? 1 : 0, background: mine ? C.ground : "none", display: "flex", alignItems: "center", height: 100, fontFamily: SANS, fontSize: 56, letterSpacing: "-0.02em", color: mine ? C.text : C.text2, opacity: on(t, 0.1, 0.3) }}>
              <div style={{ width: 350, fontWeight: mine ? 600 : 400 }}>{l.name}</div>
              <div style={{ width: Math.max(4, ((full * us) / slowest) * p), height: 44, borderRadius: "0 8px 8px 0", background: mine ? C.clay : C.bar }} />
              <div style={{ marginLeft: 30, fontFamily: MONO, fontSize: 48, opacity: p >= 1 ? 1 : 0 }}>{us.toFixed(3)}</div>
            </div>
          );
        })}
      </div>
      <div style={{ position: "absolute", left: 130, bottom: 56, fontFamily: SANS, fontSize: 48, letterSpacing: "-0.02em", color: C.text2, opacity: on(t, 0.4) }}>
        Microseconds per input. Shorter is faster. <span style={{ color: C.mute }}>Experimental tock.</span>
      </div>
    </AbsoluteFill>
  );
}

const Code = ({ children, color, style }) => <pre style={{ margin: 0, fontFamily: MONO, fontSize: 56, lineHeight: 1.45, color, ...style }}>{children}</pre>;
/** A real rewrite from the loop on labs.tickerz.com: a longer program, and the shorter one that replaced it. */
function Loop({ t }) {
  const { swap, count } = scenes.loop, gone = on(t, swap, 0.4), n = Math.round(data.loop.kept * on(t, count, 1.6));
  return (
    <AbsoluteFill style={{ padding: "110px 130px 0" }}>
      <Say>In the tock you install,<br />AI hunts for shorter code.</Say>
      <div style={{ position: "relative", marginTop: 70, height: 340 }}>
        <Code color={C.mute} style={{ position: "absolute", opacity: 1 - gone, transform: `translateY(${-gone * 30}px)` }}>{data.loop.previous.trim()}</Code>
        <Code color={C.text} style={{ position: "absolute", ...rise(on(t, swap + 0.2), 40) }}>{data.loop.next.trim()}</Code>
        <div style={{ ...rise(on(t, swap + 0.7)), position: "absolute", top: 262, fontFamily: SANS, fontSize: 48, letterSpacing: "-0.02em", color: C.clay }}>Its biggest cut so far. Same answer on all 256 inputs.</div>
      </div>
      <div style={{ ...rise(on(t, count)), position: "absolute", left: 130, right: 130, bottom: 84, display: "flex", alignItems: "baseline", gap: 40, borderTop: `2px solid ${C.strong}`, paddingTop: 34 }}>
        <span style={{ fontFamily: MONO, fontSize: 132, lineHeight: 1, letterSpacing: "-0.04em", color: C.text }}>{n.toLocaleString("en-US")}</span>
        <span style={{ fontFamily: SANS, fontSize: 56, letterSpacing: "-0.02em", color: C.text2 }}>shorter programs kept. It tries again every two minutes.</span>
      </div>
    </AbsoluteFill>
  );
}

function End({ t }) {
  return (
    <AbsoluteFill style={{ flexDirection: "row", alignItems: "center", padding: "0 130px" }}>
      <div>
        <Say style={{ fontSize: 170 }}>Change<br />the logo.</Say>
        <div style={{ ...rise(on(t, 0.6)), marginTop: 70, fontFamily: SANS, fontWeight: 500, fontSize: 76, letterSpacing: "-0.03em", color: C.clay }}>tock.tickerz.com</div>
      </div>
      <Mark of={data.mark} size={760} style={{ marginLeft: "auto" }} />
    </AbsoluteFill>
  );
}

const VIEWS = { logo: Logo, name: Name, race: Race, loop: Loop, end: End };
export default function Film() {
  const { fps } = useVideoConfig(), now = useCurrentFrame() / fps;
  const [id, scene] = Object.entries(scenes).findLast(([, s]) => s.at <= now + 1e-6);
  const View = VIEWS[id];
  return <AbsoluteFill style={{ background: C.ground, fontFeatureSettings: "'tnum'" }}><View t={now - scene.at} /></AbsoluteFill>;
}
