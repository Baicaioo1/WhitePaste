# DESIGN — WhitePaste (Apple Liquid Glass · Operate Mode)

## Visual World

Layered **Apple Liquid Glass** adapted for both macOS (native `NSGlassEffectView` / `NSVisualEffectView` backdrop) and Windows (Acrylic/Mica backdrop), inheriting `Agy-Borad v2.0.0`'s refined translucent tokens and `WhitePin`'s Apple Blue accent.

- **Appearance**: Follows OS (`system`), or pinned `dark` / `light`.
- **Dark Palette**:
  - Window glass tint: `rgba(12, 14, 22, 0.56)` (allows real desktop wallpaper to bleed through)
  - Card glass surface: `linear-gradient(160deg, rgba(255,255,255,0.092), rgba(255,255,255,0.032))`
  - Selected surface: `rgba(10, 132, 255, 0.22)` with `1px solid rgba(90, 168, 255, 0.55)`
  - Top specular edge: `inset 0 1px 0 rgba(255, 255, 255, 0.18)`
  - Outer contrast rim: `1px solid rgba(0, 0, 0, 0.45)` (prevents washout over white windows)
  - Primary text `#F5F7FC`, secondary `#C7CEE0`, muted `#929CB5`
- **Light Palette**:
  - Window glass tint: `rgba(244, 247, 253, 0.68)`
  - Card glass surface: `linear-gradient(160deg, rgba(255,255,255,0.84), rgba(255,255,255,0.58))`
  - Selected surface: `rgba(10, 132, 255, 0.14)` with `1px solid rgba(10, 132, 255, 0.48)`
  - Top specular edge: `inset 0 1px 0 rgba(255, 255, 255, 0.96)`
  - Primary text `#111318`, secondary `#3B4257`, muted `#5A647C`
- **Accent**: Apple Blue `#0A84FF` (active selection, primary actions, focus rings).
- **Semantic States**: Success `#30D158` (dark) / `#15803D` (light), Warning `#F59E0B` (paused), Danger `#FF453A` (delete/error).

## Typography & Density

- UI font stack: `-apple-system, BlinkMacSystemFont, "SF Pro Text", "PingFang SC", "Segoe UI", "Microsoft YaHei UI", sans-serif`
- Monospace stack (code, HEX/RGB, shortcuts, timestamps): `"SF Mono", ui-monospace, "Cascadia Code", Menlo, Monaco, monospace`
- Base UI size `12.5–13px`, tight Operate ratio, `font-variant-numeric: tabular-nums` on counts, sizes, timestamps, and shortcut badges.

## Layout Modes

1. **Floating** (`920×620` default, resizable): Capsule title bar + left filter/collections rail + virtualized clip stream + collapsible PastePal Inspector panel.
2. **Bottom Dock** (92% width × `310px` height): Horizontal pill filter bar + horizontal PasteNow-style card strip.
3. **Side Drawer** (`420px` width × 92% height): Compact rail-free header with filter pills + vertical card/list stack.

## Motion & Accessibility

- Restrained `150–220ms` transitions using `cubic-bezier(0.22, 1, 0.36, 1)`.
- Subtle SVG fractal-noise glass grain (`opacity: 0.025`).
- Full `@media (prefers-reduced-motion: reduce)` disables non-essential motion.
- Keyboard-first focus rings and full contrast (≥4.5:1 on body text and placeholders).
