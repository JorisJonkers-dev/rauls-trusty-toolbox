---
status: accepted
date: 2026-11-30
---
# Mouse sensitivity can match a player's CS2 or Valorant setting

Players who move between games want the same hand movement to turn the view the same amount in New Vegas as in
Counter-Strike 2 or Valorant. The settings page offers "Match sensitivity to" with CS2 and Valorant, and a number in
that game's own unit. Raul turns that into the New Vegas value.

**Status: Accepted** (2026-11-30). The conversion formula and its test are decided here. The New Vegas constant is **not** known yet;
it must be measured (below) and is not to be invented.

## What the engine does

From the research of the engine's look code (`components/nv-rs`, `crates/jip/src/commands/jip_fn_miscellaneous.rs`,
`get_camera_movement`): with a mouse, the engine multiplies the raw mouse movement counts by `fMouseHeadingSensitivity:Controls`
(read from its settings block), and negates y when `bInvertYValues:Controls` is set. So for the mouse, the view turn per
count is linear in `fMouseHeadingSensitivity`:

    degrees_per_count_NV = K * fMouseHeadingSensitivity

where `K` (degrees of view yaw per count at sensitivity 1.0) is the one unknown. The controller path divides by 1500
and is not used here.

## What the other games do

A player's setting in each game gives degrees of yaw per mouse count:

- CS2: `degrees_per_count = sensitivity * m_yaw`, with `m_yaw` 0.022 by default.
- Valorant: `degrees_per_count = sensitivity * 0.07`.

Sources checked on 2026-11-30:

- CS2 `m_yaw` 0.022: listed as the default in community command references (csdb.gg `m_yaw`, Liquipedia "Mouse Settings").
  No Valve documentation was found, so this is **not** an official value.
- Valorant yaw 0.07: listed by converter sites and guides (csdb.gg sensitivity converter, Recharge, Gfinity). No Riot
  documentation was found; the sources repeat one another. **Not** an official value.

Both stay unconfirmed until checked in the game (rotate a fixed number of counts and measure the turn) or until the
publisher documents them. The tests pin the formula, not the constants, so a corrected constant changes one line.

## Decision: the formula

```text
fMouseHeadingSensitivity = (sensitivity_in_game * game_constant) / K
```

`fMouseHeadingSensitivity` is the value in `FalloutPrefs.ini`, `[Controls]`. The page's Mouse sensitivity slider (1.0 to
10.0) is that value divided by 0.0007, so the game's default of 0.0035 is the slider's 5.0 (ADR 0029, the per-key table).

`game_constant` is `m_yaw` for CS2 and `0.07` for Valorant. `K` is a constant in `raul-core`:

```rust
/// Degrees of view yaw per mouse count at fMouseHeadingSensitivity 1.0. UNMEASURED: see ADR S1.
/// Until it is measured, matching is not offered and the page says so.
pub const NV_DEGREES_PER_COUNT_AT_UNIT_SENSITIVITY: Option<f64> = None;
```

The conversion returns an error for `None`. Its test pins the formula with a test-only value of `K` (for example 0.1),
so the arithmetic is fixed before the measured value exists: CS2 at 2.0 with `m_yaw` 0.022 and a `K` of 0.1 gives
`0.44 / 0.1 = 4.4`. The test also pins that the value is clamped to the range the game's own control accepts, and that
the reverse conversion returns the same number to within floating-point error.

## How to measure K (not done here)

Run it in `components/nv-rs`, not in the GUI:

1. Start the engine in its test harness with mouse input under script control (no acceleration, no smoothing).
2. For `fMouseHeadingSensitivity` in {0.5, 1.0, 2.0} and mouse counts in {50, 100, 200} in x, record the camera yaw before and
   after one frame, in radians from the player's heading, and convert to degrees.
3. Fit `degrees = K * sensitivity * counts`. Accept if the three sensitivities agree within 1 % and the counts give the
   same K within 1 %; otherwise the engine adds something (acceleration, a dead zone) and that is recorded before any
   number is used.
4. Put the measured K, with the run's date, build and the table, into this ADR and into the constant. Only then does
   "Match sensitivity" appear on the page.

The measurement is a pull request in `nv-rs`, then a pointer bump in the toolbox.

## Consequences

- Matching is an ordinary setting: the page shows the resulting New Vegas value and the game it came from, and the
  setting is one of the mapped fields of ADR I1.
- Until K is measured, the page offers the number box only, with no match. That is the honest state, not a placeholder.
