// Generate WhiteDesk/WhitePin-matched 8.30%-margin blue-gradient WhitePaste app icon
// plus a crisp monochrome macOS template tray icon using zero external dependencies.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const ROOT = path.resolve(import.meta.dirname, "..");
const RESOURCES = path.join(ROOT, "resources");
fs.mkdirSync(RESOURCES, { recursive: true });

function clamp01(v) {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

function hypot(a, b) {
  return Math.hypot(a, b);
}

function sdRoundRect(px, py, cx, cy, hx, hy, r) {
  const dx = Math.abs(px - cx) - (hx - r);
  const dy = Math.abs(py - cy) - (hy - r);
  const outer = hypot(Math.max(dx, 0), Math.max(dy, 0));
  const inner = Math.min(Math.max(dx, dy), 0);
  return outer + inner - r;
}

function crc32Table() {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[i] = c >>> 0;
  }
  return table;
}
const CRC_TABLE = crc32Table();

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const t = Buffer.from(type, "ascii");
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(Buffer.concat([t, data])), 0);
  return Buffer.concat([len, t, data, crcBuf]);
}

function encodePng(width, height, rgba) {
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (stride + 1)] = 0; // filter none
    rgba.copy(raw, y * (stride + 1) + 1, y * stride, (y + 1) * stride);
  }
  const idat = zlib.deflateSync(raw, { level: 9 });
  return Buffer.concat([sig, pngChunk("IHDR", ihdr), pngChunk("IDAT", idat), pngChunk("IEND", Buffer.alloc(0))]);
}

function blendPixel(buf, idx, sr, sg, sb, sa) {
  if (sa <= 0) return;
  const dr = buf[idx] / 255;
  const dg = buf[idx + 1] / 255;
  const db = buf[idx + 2] / 255;
  const da = buf[idx + 3] / 255;
  const outA = sa + da * (1 - sa);
  if (outA <= 0) return;
  const r = (sr * sa + dr * da * (1 - sa)) / outA;
  const g = (sg * sa + dg * da * (1 - sa)) / outA;
  const b = (sb * sa + db * da * (1 - sa)) / outA;
  buf[idx] = Math.round(clamp01(r) * 255);
  buf[idx + 1] = Math.round(clamp01(g) * 255);
  buf[idx + 2] = Math.round(clamp01(b) * 255);
  buf[idx + 3] = Math.round(clamp01(outA) * 255);
}

function renderAppIcon(size) {
  const rgba = Buffer.alloc(size * size * 4);
  const s = size;
  const u = s / 256;
  const aa = Math.max(0.7, 0.9 * (256 / s));

  // Match WhiteDesk v1.2.1 outer margin: 8.30% each side -> ~83.4% tile, 22.37% corner radius
  const pad = s * 0.083;
  const box = s - 2 * pad;
  const cx = s * 0.5;
  const cy = s * 0.5;
  const hx = box * 0.5;
  const hy = box * 0.5;
  const rad = box * 0.2237;

  // Back frosted glass history card (slightly rotated left-back for layered clipboard depth)
  const backCx = 104 * u;
  const backCy = 138 * u;
  const backHx = 50 * u;
  const backHy = 58 * u;
  const backR = 13 * u;
  const angle = -0.14;
  const cosA = Math.cos(angle);
  const sinA = Math.sin(angle);

  // Foreground crisp pure-white clipboard board
  const boardCx = 136 * u;
  const boardCy = 140 * u;
  const boardHx = 52 * u;
  const boardHy = 61 * u;
  const boardR = 14 * u;

  // Top metal-style white clip pill
  const clipCx = boardCx;
  const clipCy = 78 * u;
  const clipHx = 25 * u;
  const clipHy = 11.5 * u;
  const clipR = 6.5 * u;

  for (let y = 0; y < size; y++) {
    const py = y + 0.5;
    for (let x = 0; x < size; x++) {
      const px = x + 0.5;
      const idx = (y * size + x) * 4;

      const dBg = sdRoundRect(px, py, cx, cy, hx, hy, rad);
      const bgCov = clamp01(0.5 - dBg / aa);
      if (bgCov <= 0) continue;

      const gy = clamp01((py - pad) / box);
      const gx = clamp01((px - pad) / box);
      const t = clamp01(0.62 * gy + 0.38 * gx);
      const glow = Math.max(0, 1 - hypot((gx - 0.3) * 1.12, (gy - 0.14) * 1.38)) * 0.22;

      // Sky-cyan (#0C94FF) -> Royal cobalt (#5E52EE) diagonal gradient
      let r = clamp01((12 + t * 82) / 255 + glow);
      let g = clamp01((148 - t * 66) / 255 + glow * 0.85);
      let b = clamp01((255 - t * 17) / 255 + glow * 0.52);

      // Subtle inner top specular rim on the squircle
      const rim = clamp01(1 - Math.abs(dBg + 1.4 * u) / Math.max(1, 1.4 * u)) * (1 - gy * 0.72) * 0.28;
      r = clamp01(r + rim);
      g = clamp01(g + rim);
      b = clamp01(b + rim);

      rgba[idx] = Math.round(r * 255);
      rgba[idx + 1] = Math.round(g * 255);
      rgba[idx + 2] = Math.round(b * 255);
      rgba[idx + 3] = Math.round(bgCov * 255);

      // Rotated translucent frosted back history card
      const lx = (px - backCx) * cosA - (py - backCy) * sinA;
      const ly = (px - backCx) * sinA + (py - backCy) * cosA;
      const dBackShadow = sdRoundRect(lx, ly - 4 * u, 0, 0, backHx, backHy, backR);
      const shBack = Math.pow(clamp01(1 - Math.max(0, dBackShadow) / (12 * u)), 2) * 0.16 * bgCov;
      if (shBack > 0) blendPixel(rgba, idx, 0.05, 0.1, 0.32, shBack);

      const dBack = sdRoundRect(lx, ly, 0, 0, backHx, backHy, backR);
      const backCov = clamp01(0.5 - dBack / aa) * bgCov;
      const backStroke = clamp01(0.5 - (Math.abs(dBack + 1.5 * u) - 1.35 * u) / aa) * bgCov;
      if (backCov > 0) {
        const backGrad = 0.28 + 0.11 * clamp01(1 - (ly + backHy) / (2 * backHy));
        blendPixel(rgba, idx, 0.94, 0.97, 1, backCov * backGrad);
      }
      if (backStroke > 0) {
        blendPixel(rgba, idx, 1, 1, 1, backStroke * 0.68);
      }

      // Drop shadow under main white clipboard
      const dBoardShadow = sdRoundRect(px, py - 5.5 * u, boardCx, boardCy, boardHx, boardHy, boardR);
      const shBoard = Math.pow(clamp01(1 - Math.max(0, dBoardShadow) / (14 * u)), 2) * 0.22 * bgCov;
      if (shBoard > 0) blendPixel(rgba, idx, 0.04, 0.09, 0.3, shBoard);

      // Foreground pure-white Liquid Glass clipboard board (frosted sheet + bright crisp border)
      const dBoard = sdRoundRect(px, py, boardCx, boardCy, boardHx, boardHy, boardR);
      const dClip = sdRoundRect(px, py, clipCx, clipCy, clipHx, clipHy, clipR);
      const boardCov = clamp01(0.5 - dBoard / aa) * bgCov;
      const clipCov = clamp01(0.5 - dClip / aa) * bgCov;

      // Halo separation around foreground clip from back card
      if (boardCov > 0) {
        const boardGy = clamp01((py - (boardCy - boardHy)) / (2 * boardHy));
        const br = 0.97 - boardGy * 0.04;
        const bg = 0.985 - boardGy * 0.03;
        const bb = 1.0;
        blendPixel(rgba, idx, br, bg, bb, boardCov * 0.95);

        // Clean inner accent pill lines representing copied items
        const line1 = sdRoundRect(px, py, boardCx - 1 * u, 118 * u, 30 * u, 5.2 * u, 5.2 * u);
        const line2 = sdRoundRect(px, py, boardCx - 6 * u, 141 * u, 25 * u, 5.2 * u, 5.2 * u);
        const line3 = sdRoundRect(px, py, boardCx - 13 * u, 164 * u, 18 * u, 5.2 * u, 5.2 * u);
        const dot = hypot(px - (boardCx + 21 * u), py - 164 * u) - 6.8 * u;

        const c1 = clamp01(0.5 - line1 / aa);
        const c2 = clamp01(0.5 - line2 / aa);
        const c3 = clamp01(0.5 - line3 / aa);
        const cDot = clamp01(0.5 - dot / aa);

        if (c1 > 0) blendPixel(rgba, idx, 0.14, 0.52, 0.98, c1 * 0.88);
        if (c2 > 0) blendPixel(rgba, idx, 0.25, 0.57, 0.97, c2 * 0.58);
        if (c3 > 0) blendPixel(rgba, idx, 0.32, 0.61, 0.96, c3 * 0.38);
        if (cDot > 0) blendPixel(rgba, idx, 0.22, 0.78, 0.56, cDot * 0.9);
      }

      // Soft recessed cutout notch behind clip pill
      const dClipCut = sdRoundRect(px, py, clipCx, clipCy + 1 * u, clipHx + 3.2 * u, clipHy + 3.2 * u, clipR + 2.5 * u);
      const cutCov = clamp01(0.5 - dClipCut / aa) * bgCov;
      if (cutCov > 0 && boardCov > 0) {
        blendPixel(rgba, idx, 0.12, 0.45, 0.96, cutCov * 0.24);
      }

      // Crisp white top clip bar with tiny inner cobalt slot
      if (clipCov > 0) {
        const slot = sdRoundRect(px, py, clipCx, clipCy, 9 * u, 2.7 * u, 2.7 * u);
        const slotCov = clamp01(0.5 - slot / aa);
        blendPixel(rgba, idx, 1, 1, 1, clipCov);
        if (slotCov > 0) blendPixel(rgba, idx, 0.12, 0.48, 0.98, slotCov * 0.78);
      }
    }
  }
  return encodePng(size, size, rgba);
}

function renderTrayIcon(size) {
  // Pure monochrome black template glyph (macOS adapts tint automatically when iconAsTemplate=true)
  const rgba = Buffer.alloc(size * size * 4);
  const u = size / 64;
  const aa = 0.75;

  for (let y = 0; y < size; y++) {
    const py = y + 0.5;
    for (let x = 0; x < size; x++) {
      const px = x + 0.5;
      const idx = (y * size + x) * 4;

      const dOuter = sdRoundRect(px, py, 32 * u, 34 * u, 19 * u, 22 * u, 6 * u);
      const dInner = sdRoundRect(px, py, 32 * u, 34 * u, 13.5 * u, 16.5 * u, 3 * u);
      const ring = Math.max(dOuter, -dInner);
      const dClip = sdRoundRect(px, py, 32 * u, 12.5 * u, 10 * u, 4.5 * u, 2.8 * u);
      const dL1 = sdRoundRect(px, py, 32 * u, 29 * u, 8.5 * u, 2.3 * u, 2.2 * u);
      const dL2 = sdRoundRect(px, py, 29.5 * u, 38 * u, 6 * u, 2.3 * u, 2.2 * u);

      const alpha = Math.max(
        clamp01(0.5 - ring / aa),
        clamp01(0.5 - dClip / aa),
        clamp01(0.5 - dL1 / aa),
        clamp01(0.5 - dL2 / aa)
      );
      rgba[idx] = 0;
      rgba[idx + 1] = 0;
      rgba[idx + 2] = 0;
      rgba[idx + 3] = Math.round(alpha * 255);
    }
  }
  return encodePng(size, size, rgba);
}

const appPng = renderAppIcon(1024);
fs.writeFileSync(path.join(RESOURCES, "app_icon.png"), appPng);
const trayPng = renderTrayIcon(64);
fs.writeFileSync(path.join(RESOURCES, "tray_icon.png"), trayPng);
console.log(`Generated resources/app_icon.png (${appPng.length} bytes) and resources/tray_icon.png (${trayPng.length} bytes)`);
