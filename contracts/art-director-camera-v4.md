BLACKFORGE ART DIRECTOR - CAMERA SPEC v4 (executable)
Scope: cameras only. No geometry, no materials, no props placement.
Paste blocks at the end go into titan_feature.rs (EYE_REL/LOOK_REL,
t>=75) and titan_camera.rs (Act I, 4 keys). Everything else is verdict,
acceptance, and NOT-CAMERA orders for engineering.

MEASURED CONSTANTS (from source, 2026-12-27)
- Vertical FOV 70 deg (scene.rs view_proj). Visible height at distance
  d = 1.4004 * d. Planning % = Titan span / (1.4004 * eye-to-look dist).
  Acceptance is measured on re-rendered stills, crest-to-foot pixels /
  720. Tolerance +-7 points vs planning % (low-angle projection).
- Titan height: foot y=0 (plinth top 0.36 in bay) to crest fin top
  y=10.36 awake. Planning span 10.4 m. Antennae to 10.7, excluded.
- Titan root: x=TITAN_X=6.0 in bay, z=0 always. Faces +X (east).
  Reactor core on east face at root_x+2.24, y~6.2. Hips z=+-0.95.
  Pauldron outer extent z=+-3.85, x extent root-2.15..root+2.4.
- Cradle (emitted t<150, static at bay): towers at x=2.6 and x=9.4,
  z=+-5.6, half 0.32, y 0..8.8. Cross braces at z=+-5.6, centres
  (4.7,2.2) (5.55,4.3) (6.4,6.4) (7.25,8.5), half (0.85,0.18,0.18).
  Overhead bridge x=3.6, y=11.3, z -8.6..8.6. Plinth x 1..11,
  z +-4.6, top y=0.36.
- Hall: x -60..60, z +-18, height 12. East door plane x=60, opening
  |z|<8.0, y<7.0 (forge_world). Eye rule (binding): any eye with
  |eye_x-60|<1.5 must have |z|<7.8 and y<6.8.
- Machinery lane: conveyor north z=-13; press far west x=-36.
  Crate clusters observed in stills at |z|>=12. Camera lane |z|<=10
  is crate-free in every still judged. One exception: Act IV arc key
  t=315 at z=+13 (Titan stationary) - render-verify, see below.

CONTRACT RULES (all new keys obey)
- eye = (root_x+dx, y, z), look = (root_x+lx, ly, lz). Titan z=0.
- Horizontal eye distance from root axis >5 m at every t (design >=9 m
  on all t>=75 segments incl. interpolation midpoints, except none).
- Look horizontal offset from root axis <=2.5 m (limit 6 m).
- Continuity: offset travel <=6 m per 15 s segment, EXCEPT deliberate
  arcs flagged below (azimuth rate and min radius stated per arc).
  No azimuth sign flips. No segment may cut radius <9 m from root axis.
- Doorway: eye_x crosses 60 only on segment 450-465, at z=6.9, y=2.5.
  PASS by construction.

ROOT_X AT KEYS (for paste verification, feature_root_x)
75:6.0 90:7.2 105:10.2 120:13.8 135:16.8 150:18.0 165:18.8 180:21.1
195:24.5 210:28.6 225:33.0 240:37.4 255:41.5 270:44.9 285:47.2
300:48.0 315:48.0 330:48.0 345:48.9 360:51.4 375:54.9 390:59.0
405:63.0 420:66.6 435:69.1 450:70.0 465:72.2 480:77.0 495:81.8
510:84.0 525:84.0 540:84.0
Door crossing: root passes x=60 at t~393-396 (inside segments
390-405 keys). Titan is 10.4 m tall, door is 7.0 m: the head is ALWAYS
above the lintel line from inside. Silhouette-in-opening is geometric-
ally impossible; composition goal is head clear of the cyan header
strip against dark wall (spot fix is NOT-CAMERA NC-3).

======================================================================
ACT I - REVEAL (t 0-75, delegates to titan_camera.rs verbatim)
Shot: low-angle monumental reveal. Viewer must feel: a cathedral
machine waking, cyan core is the brightest colour in frame by t=40.

FRAME 001200 (t=40 s, current key eye abs (14.5,2.6,-4.5))
Sees: boxy Titan ~80% of frame height between cradle pillars, low
angle, crest near top edge, cyan fragments at neck and ankles, gold
hazard patches on torso, bright white ceiling strip + spot blowout
top-right merging with the right shoulder/head edge.
Silhouette 4/5 PASS (bulk, both legs, head read; shoulder/strip merge
is the one defect). Lighting 1/5 FAIL (blown white strips dominate;
cyan reads as fragments, not a chest vein; no crimson or amber read).
Composition 4/5 (pillars frame it; headroom ~4% is tight).
Material 3/5 (slab armour reads; gold patches brighter than reactor).
Titan2 legs at t=40: dormant fold ~0 deg at awaken 0.98, legs neutral
and unified with legacy. No detachment visible. PASS (standing).

DELEGATE CHECK vs titan_camera EYE_KEYS/LOOK_KEYS (16 shots, 5 s grid)
Offsets below are rel to root (6,0,0): rel_eye = abs-(6,0,0).
 t    Shot              Verdict  New abs eye        Abs look
 0    HEART macro E     KEEP     (12.6,5.3,1.6)     (8.28,5.35,0.25)
 5    ignition drift    KEEP     (12.2,5.25,1.3)    (8.28,5.35,0.25)
 10   macro hold        KEEP     (11.6,5.5,2.4)     (8.28,5.4,0.35)
 15   pull-back west    KEEP*    (2.0,4.6,8.5)      (6.5,5.6,0.0)
 20   low SE leg dolly  KEEP     (11.0,2.0,7.5)      (7.2,2.8,0.9)
 25   shin tracking     FIX      (10.8,1.6,7.8)      (7.4,2.6,0.95) keep
 30   knee pass         FIX      (8.4,2.2,7.2)      (7.2,3.6,0.9) keep
 35   rise              KEEP     (10.0,3.2,8.5)      (6.2,5.4,0.3)
 40   crane E face      FIX      (15.0,2.0,-5.5)    (6.0,5.3,0.0)
 45   GOD NE monumental KEEP     (15.5,1.4,-8.5)    (6.0,5.6,0.0)
 50   GOD hold          KEEP     (15.0,1.8,-8.0)    (6.0,5.6,0.0)
 55   hold pre-release  KEEP     (14.5,2.0,-7.5)    (6.0,5.5,0.0)
 60   drop for step     KEEP     (12.8,1.7,5.2)      (8.0,3.2,0.8)
 65   FIRST STEP        KEEP     (12.2,0.95,4.0)    (7.4,1.3,0.95)
 70   plant moment      KEEP     (13.5,1.3,4.6)      (9.4,0.8,0.95)
 75   final fade        KEEP     (20.0,3.2,7.0)      (9.0,4.2,0.3)
FIX reasons (measurable):
 25s: current eye (9.5,1.6,6.2) is 0.28 m from the SE tower face
     (box x 9.08..9.72, z 5.28..5.92). Near-plane clip risk, tower
     fills frame edge. New eye clears tower corner by 2.6 m.
 30s: current eye-to-tower-corner 1.08 m. New eye (8.4,2.2,7.2)
     clears by 1.45 m and keeps shin/knee framing (look unchanged).
 40s: lower eye 2.6->2.0 and shift z -4.5->-5.5, look y 5.6->5.3.
     Effect: ceiling strip line drops behind the shoulder, crest
     gains headroom. Eye-to-look distance 10.1->11.1 m.
*15s KEEP with pre-approved alternate: current path crosses the
 south brace plane z=5.6 at ~(6.8,5.1), 1.3 m below brace (6.4,6.4).
 If verify frame t=15 s (frame 450) shows clearance <0.8 m to any
 brace box, paste alternate eye (3.0,4.4,10.0) rel (-3.0,4.4,+10.0).
 No other Act I key changes. Shipped short moves are kept.
Act I segment audit (5 s): 10-15 pull-back 11.3 m, azimuth 23->115
deg rel root, min radius ~5.6 m south of Titan - BRISK, kept (shipped).
15-20 arc 8.9 m, radius >=8.8 - brisk, kept. 35-40 crane arc 14.7 m,
azimuth 65->-31 deg around the east face, radius >=9 - fastest move
in the film, kept (shipped GOD crane), verify t=37.5 for strobe.
55-60 swing 12.9 m around east face, radius >=7.5 - brisk, kept.
All other segments <=3.2 m. Macro shots (0-10 s, 65 s) are exempt
from % height; eye horizontal distance from root >=6.2 m throughout.
Act I acceptance (re-render t=40): Titan span 70-80% of frame height,
crest >=4% below frame top, feet >=3% above frame bottom, no clipped
strip pixels inside head/shoulder silhouette (strip fix = NC-1).

Boundary 75 s: Act I last key abs eye (20,3.2,7.0). Act II first key
abs eye (19.0,3.0,5.0) - 2.2 m step inside the black fade. Acceptable
cut-on-black; exposure at 75 is near zero in both directors.

======================================================================
ACT II - FIRST STEPS (t 75-150) EXIT CRADLE, LOW SE THREE-QUARTER
Shot effect: low three-quarter front tracking, full body, reactor
face visible, Titan walks out of the cradle toward camera-right.
Azimuth (offset angle from +X toward +Z): 21->52 deg over the act.

FRAME 002700 (t=90 s, current keys eye (9,1.8,7.5) look (2,2,0.9))
Sees: Titan cropped at top of frame (head out), bisected by a cradle
pillar left of centre, blown white reactor ball on chest, empty dark
floor filling lower half, pale ramp slab foreground.
Silhouette 1/5 FAIL (headless, pillar-bisected, no full figure).
Lighting 1/5 FAIL (reactor clipped white; flat hall; look y=2.0 is
the crop bug). Composition 1/5 FAIL (dead floor ~45% of frame).
Material 2/5 (armour hidden behind pillar and glare).
Titan2 gait at t=90 (phase 0.0, feet split fore/aft +-0.85 m):
UNREADABLE at this framing. Cyan shin tiles appear on the legacy
shins; no obvious floating slabs because the legs are small, cropped
and partly behind the pillar/plinth. FAIL (framing). Detachment
cannot be judged here - mandatory re-judge on the t=90 verify render
with the keys below (see NC-5). Do not sign off gait from frame 2700.

NEW KEYS (t, root_x, EYE_REL dx/y/z, LOOK_REL, planning Titan %)
 75   6.0   (+13.0,3.0,+5.0)  (+2.5,4.6,0)   63%
 90   7.2   (+11.0,2.4,+5.0)  (+1.5,4.9,0)   67%
 105  10.2  (+10.0,2.2,+6.0)  (+1.5,5.0,0)   69%
 120  13.8  (+9.0,2.0,+7.0)   (+1.5,5.0,0)   70%
 135  16.8  (+8.0,2.2,+8.0)   (+1.5,5.0,0)   70%
 150  18.0  (+7.0,2.4,+9.0)   (+1.5,4.9,0)   68%
What changes: look y 2.0->4.9 at t=90 (head back in frame), eye stays
east with |z|<=5 until root passes the SE tower (x=9.4, t~102) so the
sightline never crosses z=5.6 tower/brace zone (min clearance to
tower (9.4,5.6) on segment eye->Titan: 4.2 m at t=90, then root>9.4
removes the tower from the sightline entirely). Segment travels
<=2.1 m/15 s. No brace crossing: eye z stays <=9 while x>=15 abs
until t=150 (eye abs (25,2.4,9)), well east of all cradle boxes.
Acceptance: t=90 verify render - full figure head-to-foot 62-72%,
head crest in frame, both feet + plinth edge visible, sightline
clears SE tower by >=2 m on screen (tower outside Titan silhouette).

======================================================================
ACT III - LONG HALL (t 150-300) THREE-QUARTER FRONT TRACKING
Shot effect: slow tracking three-quarter front (azimuth 52->27 deg),
Titan 60-70%, face + reactor + both legs in stride together.
NO pure profile at any key. Camera height rises 2.4->4.2 gentle.

FRAME 006000 (t=200 s, current interp eye offset ~(6.0,3.5,10.5))
Sees: Titan in near-profile. Legacy legs merged into one vertical
column on slab feet. Titan2 shin/foot assemblies float detached
~2 m west of the column with cyan tiles, feet off the floor. White
reactor glare blob on the flank. Orange crates both sides, white
ceiling strips, empty hall.
Silhouette 2/5 FAIL (tower/column, legs merged, head turned away).
Lighting 1/5 FAIL (white glare + flat fluorescents, no amber depth).
Composition 2/5 FAIL (profile column left-of-centre, hall dominates).
Material 2/5 FAIL (floating slabs read as debris).
Titan2 gait at t=200 (phase 0.667, left knee bent 22 deg): FAIL.
The articulated legs do not connect to the legacy legs: legacy legs
stay vertical (build_leg reads only step01 for the right leg;
feature pose feeds it a sin lift, left legacy leg never steps),
while titan2 hips swing +-14 deg. In profile the far titan2 shin
assembly hangs in open air beside the column, planted foot nowhere
near its legacy foot. This is geometry sync, not camera: see NC-5.
Camera fix below separates the legs on screen (three-quarter), which
will MASK part of the detach - that is why NC-5 acceptance is a
silhouette-overlap measurement, not an eyeball pass.

NEW KEYS
 150  18.0  (+7.0,2.4,+9.0)    (+1.5,4.9,0)   68%   (= Act II end)
 165  18.8  (+8.0,2.6,+9.0)    (+1.5,4.9,0)   65%
 180  21.1  (+9.0,2.8,+9.0)    (+1.5,5.0,0)   62%
 195  24.5  (+9.0,3.0,+8.0)    (+1.5,5.0,0)   67%
 210  28.6  (+10.0,3.2,+8.0)   (+1.5,5.1,0)   63%
 225  33.0  (+10.0,3.4,+7.0)   (+1.5,5.1,0)   67%
 240  37.4  (+11.0,3.6,+7.0)   (+2.0,5.2,0)   65%
 255  41.5  (+11.0,3.8,+6.0)   (+2.0,5.2,0)   68%
 270  44.9  (+12.0,4.0,+6.0)   (+2.0,5.2,0)   63%
 285  47.2  (+12.0,4.2,+6.0)   (+2.0,5.2,0)   63%
 300  48.0  (+9.0,3.8,+10.0)   (+2.0,5.2,0)   60%   arc begins
Segment travels 150-285: <=1.4 m/15 s. Azimuth drift only.
Occlusion: eye z<=10 keeps sightline in the crate-free lane; crates
in frame 6000 sit at |z|>=12 and never cross eye->Titan segment.
Acceptance: t=200 verify render - Titan 60-70%, face and reactor
visible, BOTH legs separated on screen (gap between leg columns
>=8% of frame width at mid-shin), no key at azimuth >60 deg.

======================================================================
ACT IV - DOORWAY (t 300-450) THRESHOLD BACK-SILHOUETTE PUSH-IN
Shot effect: during the threshold pause (root holds 48, t=300-330)
the camera arcs around the Titan's south flank from front-east
(azimuth 48 deg) to behind-side (141 deg) at held radius - a crane
arc around a stationary statue. Then a slow push-in from behind-
side as the Titan crosses the door: backlit dark figure in the
opening, legs separated left/right on screen, stride read from
alternating foot lift. Reactor is NOT visible from behind - correct
for this grammar; cyan comes from the door posts.

FRAME 012000 (t=400 s, current interp eye offset ~(-15.5,3.2,8.3))
Sees: Titan back three-quarter in the doorway, dark against clipped
white opening, cyan door posts read, head poking above the lintel
merging with the cyan header strip and spot-washed grey wall,
overhead spot blowout top-left, washed floor, Titan ~48% height,
left of centre. Feet doubled (legacy slab + titan2 foot per leg).
Silhouette 3/5 PASS- (best of the five; head-at-lintel defect).
Lighting 1/5 FAIL (opening clipped white, not dawn amber; spot
washes wall/floor flat). Composition 3/5 (Titan off-axis, ~48%).
Material 3/5 (backpack/fins read dark; legs muddled).
Titan2 gait at t=400 (phase 0.333, right knee bent 22 deg): MARGINAL
FAIL. From behind, the bent knee hides; each leg shows two foot
slabs (legacy + titan2 offset fore/aft ~0.85 m at extremes) which
reads as a muddled step, not a clean plant/lift. Same NC-5 sync
defect as Act III, less visible from behind. Re-judge at t=400
verify render with NC-5 acceptance below.

NEW KEYS (arc keys 300-330, then push-in)
 300  48.0  (+9.0,3.8,+10.0)   (+2.0,5.2,0)   60%
 315  48.0  (-2.0,3.2,+13.0)   (+2.0,5.2,0)   54%  south flank, paused
 330  48.0  (-11.0,2.8,+9.0)   (+2.0,5.2,0)   46%  walk resumes
 345  48.9  (-13.0,2.4,+7.0)   (+2.0,5.2,0)   44%
 360  51.4  (-13.0,2.0,+6.0)   (+2.0,5.2,0)   45%
 375  54.9  (-12.0,1.8,+5.0)   (+2.0,5.2,0)   49%
 390  59.0  (-11.0,1.8,+5.0)   (+2.0,5.2,0)   52%
 405  63.0  (-9.0,1.9,+4.0)    (+2.0,5.1,0)   61%  THRESHOLD PUSH
 420  66.6  (-11.0,2.2,+5.0)   (+2.0,5.2,0)   52%
 435  69.1  (-12.0,2.5,+6.0)   (+2.0,5.2,0)   48%
 450  70.0  (-15.0,2.8,+6.0)   (+2.0,5.2,0)   41%  wide exit, Act V bdry
Arc segments: 300-315 travel 11.4 m, azimuth 48->99 deg, min radius
13.2 m. 315-330 travel 9.8 m, azimuth 99->141 deg, min radius 12.8 m.
Deliberate crane arc during pause; Titan stationary so the profile
moment at 315 (due south) is a statue pass, not a walking profile.
Push-in segments travel <=3.0 m/15 s. Eye abs x stays <=57 until
450 (inside hall); door-plane rule only engages on Act V segment.
Threshold acceptance (t=405 verify): Titan 56-66%, centred within
+-10% of frame width in the opening, head clear of cyan header
strip by >=3% frame height (head above lintel against wall is
forced geometry; separation from the strip is the camera job,
separation from the lit wall is NC-3). At t=315 verify: no crate
occludes >10% of Titan width (sole z>10 eye key).

======================================================================
ACT V - APRON (t 450-540) DOLLY OUT THE DOOR, SE REVEAL VS SKY
Shot effect: camera dollies out through the doorway (the one door-
plane crossing), swings the Titan's south-east flank in a held-
radius exit arc, settles low SE looking NW: Titan 60%+ against sky,
facade pushed to frame edge. Slow pull-back to fade.

FRAME 015000 (t=500 s, current interp eye offset ~(16.5,2.7,-9.0))
Sees: small grey Titan ~42% height on pale apron, same grey value as
the facade directly behind its shoulders, uniform mustard sky (55%
of frame), scattered yellow bollards, no shadow direction.
Silhouette 2/5 FAIL (grey-on-grey, does not own frame).
Lighting 1/5 FAIL (flat frontal, no dawn gradient, no long shadow).
Composition 2/5 FAIL (small, low-centre, dead sky).
Material 2/5 FAIL (Titan merges into facade value).
Titan2 gait at t=500: unreadable at this size/framing. FAIL
(framing). Re-judge only if NC-5 lands; gait is not the Act V defect.

NEW KEYS
 450  70.0  (-15.0,2.8,+6.0)   (+2.0,5.2,0)   41%  (= Act IV end)
 465  72.2  (-6.0,2.2,+8.0)    (+1.5,5.0,0)   65%  through doorway
 480  77.0  (+4.0,1.8,+10.0)   (+1.0,5.0,0)   68%  SE flank arc end
 495  81.8  (+8.0,1.5,+8.0)    (+1.0,5.0,0)   66%
 510  84.0  (+8.0,1.4,+9.0)    (+0.5,5.0,0)   60%  APRON REVEAL
 525  84.0  (+9.0,1.6,+10.0)   (+0.5,5.0,0)   55%
 540  84.0  (+10.0,2.0,+11.0)  (+0.5,5.0,0)   50%  fade wide
Doorway crossing (450-465): eye abs (55,2.8,6)->(66.2,2.2,8) crosses
x=60 at z=6.9, y=2.5. Rule |z|<7.8, y<6.8 PASS with 0.9 m margin.
Travel 9.2 m/15 s - deliberate dolly-through-door push, flagged.
Exit arc (465-480): travel 10.2 m, azimuth 127->68 deg, interpolation
midpoint offset (-1,+9) radius 9.1 m - clears pauldrons (z extent
3.85) by >5 m. BRISKEST t>=75 segment; verify t=472 (frame 14160):
radius >=9 m throughout, no strobe. Segments 480-540 <=4.5 m/15 s.
Facade geometry: at t=510 eye abs (92,1.4,9), Titan (84,0): sightline
extended hits x=60 at z=-27, beyond the facade edge (z=-18) - Titan
background is sky, facade only at frame edge. At t=495 sightline
hits x=60 at z=-23: sky. (Current keys hit z=+12, mid-facade: that
is the frame-15000 grey-on-grey bug, fixed by steepening the angle:
|dz/dx| >=1.0 at 495/510.)
Acceptance (t=510 verify): Titan 55-65%, upper body against sky,
facade occupies <=15% of frame width at frame edge, long shadow
present (shadow itself = NC-4), no bollard within Titan silhouette.

======================================================================
CONTINUITY AUDIT - OLD KEYS FLAGGED AND REPLACED
Old EYE_REL azimuth flips (whip-pans) removed by this spec:
165-180: travel 26.1 m, azimuth 144->47 deg. REPLACED (1.0 m).
195-210: travel 27.1 m, azimuth 37->139 deg through south. REPLACED.
225-240: travel 28.1 m flip. REPLACED. 255-270: 29.1 m flip. REPLACED.
450-465: 16 m jump. REPLACED (9.2 m dolly, door crossing computed).
465-480: 16.1 m, azimuth 120->37 deg. REPLACED (10.2 m held-radius).
480-495: 17.5 m cross-front whip. REPLACED (4.5 m).
Old look bug removed: LOOK_REL t=90 was (2,2,0.9) - the frame-2700
crop. New t=90 look (+1.5,4.9,0).
New flagged segments (deliberate, radius held): Act IV arc 300-330
(azimuth 51+42 deg/15 s at radius >=12.8, Titan paused); Act V door
dolly 450-465 and exit arc 465-480 (azimuth 59 deg/15 s, min radius
9.1 m). Everything else <=5.0 m offset travel per 15 s.

======================================================================
NOT-CAMERA ORDERS (camera cannot fix; measurable; engineering owns)
NC-1 Act I, t=35-55 sightlines: ceiling strips directly behind the
 Titan -1.5 stops (emissive x0.35); right-shoulder spot -1.0 stop
 (x0.5). Acceptance: t=40-55 re-render, zero clipped pixels inside
 head/shoulder silhouette bbox; cyan is the brightest hue in frame.
NC-2 Acts II-III, t=75-300: reactor core clips to white (frames
 2700/6000). REACTOR_CORE emissive x0.55, or bloom threshold +0.5
 stop, same window. Acceptance: glare <=5% of frame width at t=90
 and t=200; core reads cyan, not white.
NC-3 Act IV, t=360-450: overhead spot -1.5 stops (x0.35); exterior
 beyond door -1.0 stop (x0.5). Acceptance: t=400 re-render, doorway
 opening reads pale amber with <2% clipped pixels; Titan head
 separates from header wall by >=1 stop luminance.
NC-4 Act V, t=450-540: sun elevation <=12 deg, azimuth behind-left
 of Titan relative to the t=510 camera axis (rim from back-left);
 frontal exposure x0.62 (-0.7 stop: plateau key 0.60->0.37,
 t=465-525); sky dawn gradient amber horizon to pale zenith (kill
 uniform mustard). Acceptance: t=500 re-render, Titan shadow length
 >=2x Titan height; Titan-vs-facade luminance separation >=1 stop.
NC-5 GAIT SYNC (geometry/pose, Acts II-IV): legacy build_leg must
 articulate with the same per-leg hip/knee angles as titan2
 (separate left step field), or titan2 hip swing drops to <=5 deg
 until synced. Current state (frame 6000): titan2 shins detached
 from legacy column, feet floating. Acceptance on t=200 and t=400
 verify renders: each titan2 shin overlaps its legacy shin by >=50%
 of silhouette area; planted foot bottom within 0.05 m of floor;
 swing foot airborne >=0.3 m; exactly one foot slab contacts per leg.
NC-6 GAIT SPEED (pose, Acts II-IV): titan2 stride implies
 0.57 m/s (1.7 m step / 3.0 s cycle); root speed is 0.16 m/s (Act II
 avg), 0.20 (III), 0.18 (IV moving) - foot skate 0.37-0.41 m/s.
 Set stride period from instantaneous root speed per act/segment.
 Acceptance: |stride-implied - root| <=0.1 m/s at t=90/200/400.

======================================================================
PASTE BLOCK - titan_feature.rs (replace EYE_REL / LOOK_REL arrays)
const EYE_REL: [(f32, f32, f32); 32] = [
    (13.0, 3.0, 5.0), (11.0, 2.4, 5.0), (10.0, 2.2, 6.0), (9.0, 2.0, 7.0),
    (8.0, 2.2, 8.0), (7.0, 2.4, 9.0), (8.0, 2.6, 9.0), (9.0, 2.8, 9.0),
    (9.0, 3.0, 8.0), (10.0, 3.2, 8.0), (10.0, 3.4, 7.0), (11.0, 3.6, 7.0),
    (11.0, 3.8, 6.0), (12.0, 4.0, 6.0), (12.0, 4.2, 6.0), (9.0, 3.8, 10.0),
    (-2.0, 3.2, 13.0), (-11.0, 2.8, 9.0), (-13.0, 2.4, 7.0), (-13.0, 2.0, 6.0),
    (-12.0, 1.8, 5.0), (-11.0, 1.8, 5.0), (-9.0, 1.9, 4.0), (-11.0, 2.2, 5.0),
    (-12.0, 2.5, 6.0), (-15.0, 2.8, 6.0), (-6.0, 2.2, 8.0), (4.0, 1.8, 10.0),
    (8.0, 1.5, 8.0), (8.0, 1.4, 9.0), (9.0, 1.6, 10.0), (10.0, 2.0, 11.0),
];
const LOOK_REL: [(f32, f32, f32); 32] = [
    (2.5, 4.6, 0.0), (1.5, 4.9, 0.0), (1.5, 5.0, 0.0), (1.5, 5.0, 0.0),
    (1.5, 5.0, 0.0), (1.5, 4.9, 0.0), (1.5, 4.9, 0.0), (1.5, 5.0, 0.0),
    (1.5, 5.0, 0.0), (1.5, 5.1, 0.0), (1.5, 5.1, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.1, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (1.5, 5.0, 0.0), (1.0, 5.0, 0.0),
    (1.0, 5.0, 0.0), (0.5, 5.0, 0.0), (0.5, 5.0, 0.0), (0.5, 5.0, 0.0),
];
PASTE BLOCK - titan_camera.rs (Act I only, 4 edits, rest verbatim)
EYE_KEYS[5]  (25 s): (9.5, 1.6, 6.2)  -> (10.8, 1.6, 7.8)
EYE_KEYS[6]  (30 s): (8.0, 2.2, 6.0)  -> (8.4, 2.2, 7.2)
EYE_KEYS[8]  (40 s): (14.5, 2.6, -4.5) -> (15.0, 2.0, -5.5)
LOOK_KEYS[8] (40 s): (6.0, 5.6, 0.0)  -> (6.0, 5.3, 0.0)
Pre-approved alternate (only if t=15 verify fails brace clearance):
EYE_KEYS[3] (15 s): (2.0, 4.6, 8.5) -> (3.0, 4.4, 10.0)

VERIFY RENDERS AFTER PASTE (judge with load_image_for_analysis)
t=15s frame450 brace clearance; t=37.5s crane arc; t=90s frame2700
full body + gait re-judge; t=200s frame6000 gait attach (NC-5);
t=315s frame9450 arc/crate occlusion; t=400s frame12000 threshold
+ gait re-judge; t=472s frame14160 exit-arc radius; t=500s
frame15000 apron. Gait sign-off requires NC-5/NC-6 acceptance on
the t=200/t=400 renders - camera alone cannot pass it.

GAIT SUMMARY (titan2, per still judged)
frame_001200 t=40s:  PASS standing (neutral, unified).
frame_002700 t=90s:  FAIL framing (head cropped, pillar). Gait
 unreadable; detachment unverifiable. Re-judge post-paste.
frame_006000 t=200s: FAIL detach (floating titan2 shins/feet beside
 legacy column; profile merge). NC-5 + NC-6.
frame_012000 t=400s: MARGINAL FAIL (double feet per leg from
 behind; knee bend hidden). NC-5.
frame_015000 t=500s: FAIL framing (too small to judge). Not a gait
 defect at this size.

FINAL LINE: CAMERA SPEC READY
