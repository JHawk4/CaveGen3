# CaveGen3

Fast Pikmin 2 cave generation, seed search and layout judging.

**Try it in your browser: https://jhawk4.github.io/CaveGen3/**

CaveGen3 aims to do everything [Caveripper](https://github.com/mayabyte/caveripper) does except
extracting game files, with a rewritten, much faster generator. It's checked against JHawk's
[CaveGen](https://github.com/JHawk4/CaveGen) and against Caveripper itself on every change.
The game data it needs is included, so there's nothing to extract.

## Supported games

| Game | Folder | Notes |
|---|---|---|
| Pikmin 2 | `pikmin2` | Story and challenge mode. |
| Pikmin 251 | `251` | |
| Pikmin 2: New Year | `newyear` | Version 1.38, by AmigaOwl. |
| Pikmin 2: New Year Kaizo | `newyearkaizo` | Salem's harder edition of New Year, version 1.4. Same caves and names as New Year, with new spawns and layouts. |
| Colossal Caverns | `colossal` | |
| Pikmin 216 | `216` | Version 1.3. Its generation code is assumed to be vanilla's; only the data has been checked. |
| Bikmin 269 | `bikmin` | DX definitive v1.1. Its main.dol differs from retail; generation is assumed to be vanilla's, and only the data has been checked. |
| Pikmin 2: Lands of Torture | `torture` | Version 1.9, by Quote Balrog, included with permission. Its main.dol is retail USA's, so only the data differs. Nine caves are renamed (Hole of Demons, Error Den, ...); vanilla short names still work as aliases (`torture:HoB1`). |
| Piki 2 | `piki2` | Version 3.0 (patcher of 2026-11-10, from the Drive folder linked under Anto's [trailer](https://www.youtube.com/watch?v=011XvRh17aI)), by Anto (Antopikmin), included with permission. Easy and Hard share the same cave data; their main.dol differs from retail, and generation is assumed to be vanilla's. Story caves are renamed (Dual Subterranean, Electric Voltage, ...) with vanilla short names as aliases (`piki2:BK1`); challenge mode keeps the vanilla names. Novice Training (CH2) numbers its only floor 13, so the game may not find it for floor 1; CaveGen3 generates it as floor 1. |
| Pikmin 2: Hallow's Haunt | `hallowshaunt` | Remake version 3.4 (2026-11-09, from [itch.io](https://vivvyboy.itch.io/pikmin-2-hallows-haunt-remake)), by VivvyBoy with Cloober, Klondike Twelve, Dreamer and Salem FNIX, included with permission. Story mode only: 12 caves plus 4 one-floor secret caves (Phantom Sanctum, Ghostly Galleons, Rotwood Labyrinth, Miracle Garden). The game picks its caveinfo by difficulty, so Normal is `hallowshaunt` and Easy and Hard are `hallowshaunteasy` and `hallowshaunthard` (every story cave's spawns differ). Its main.dol differs from retail; generation is assumed to be vanilla's, and the optional enemy randomizer isn't modeled. Vanilla short names work as aliases (`hallowshaunt:GK11`). |
| Pikmin 2: Regrown | `regrown` | Version 2.1 (`p2r_v21_5850e.7z`, 2026-05-27, from [GameBanana](https://gamebanana.com/mods/538208)), by Ochrehorns with Epoch Flame, Pikhacker, Pishpish, Drought Ender and WafflesMoguMogu, included with permission. Story caves keep their names, and two are new: Entombed Grotto (`EG`, 10 floors) and Woodsong Pass (`WP`, 21 floors). Challenge mode is reordered, with two new stages (Labyrinthine Abode, Pearl Heist) and several renamed. Its main.dol differs from retail; generation is assumed to be vanilla's. |
| BIKMIN PC | `bikminpc` | Version 1.0 (`bikmin_pc__v10_.zip`, 2025-07-07, from [GameBanana](https://gamebanana.com/mods/605399)), by Rheycore, Niamiko, JOEB and PishPish, the Bikmin 269 team's update of the original 2017 Bikmin, included with permission. Every story cave is renamed (Kermit Cave, Tennis Match, ...) with vanilla short names as aliases (`bikminpc:SCx3`). Kermit Cave has 4 floors, Hydrogen Hydroxide 25 and Gay Baby Jail 2. Challenge mode keeps vanilla's stages and names, except that Bully Den's layout changed and Dweevil Nest is WAHvil Nest. Its main.dol differs from retail; generation is assumed to be vanilla's. |
| Trials of Futility | `futility` | Version 1.02 (2025-12-25), by Stariele, with code by professionalnubtub and the HUD by davdii, included with permission. Challenge mode only: 30 new one-floor stages (Quiet Chamber, Bomb Factory, ...), named from the game's message table, with short names as aliases (`futility:QC`). Celestial Stash (CH30) uses the older caveinfo format, with no CapInfo, as the game allows. Its main.dol is modified; generation is assumed to be vanilla's. |

[docs/ADDING_ROMHACKS.md](docs/ADDING_ROMHACKS.md) explains how to add another romhack.

### Switch (Pikmin 2 HD)

The Switch release (2023) runs the same cave generation with a different `rand()`: musl libc's
64-bit generator instead of the GameCube's 32-bit one, so its seeds are 64 bits.

| | GameCube, Wii, Wii U | Switch |
|---|---|---|
| State update | `s * 0x41C64E6D + 0x3039` (mod 2^32) | `s * 6364136223846793005 + 1` (mod 2^64) |
| `rand()` | `(s >> 16) & 0x7FFF` | `s >> 33` |
| `randFloat()` | `rand() / 32768` | `rand() / 2^31` (as an f32) |
| Seeds | 8 hex digits | 16 hex digits |

The generator was worked out from gameplay video (Challenge Mode score rolls and the falling
letters of sublevel names), not from the Switch program, and no Switch layout has been compared
with the game yet.

- **Web page:** Advanced options → Seeds → Game version → Switch. The seed box then takes 16
  hex digits, and ‹ ›, Random seed, the judge and the seed search (with queries and counts) all
  use the Switch generator. Links carry it as `&rng=switch`.
- **Command line:** `--rng switch` for drawing layouts and `judge`.
- **Library:** `Layout::generate_with(Generator::Switch, seed, caveinfo)`, and
  `Query::matches_with` for queries.

On Switch, `(f32)rand()` can round up to 2^31, so about one `randInt` call in 2^25 would return
its limit and read past a list; CaveGen3 uses the last element instead. The aggregator, and the
command line's search, stats and count, are GameCube only for now.

## Web page

The page at https://jhawk4.github.io/CaveGen3/ runs the generator in the browser (compiled
to WebAssembly). Pick a sublevel and a seed, and it draws the layout with its treasures, teki
and gates. The address bar (and **Copy link**) keeps the sublevel, the seed and every option
that isn't at its default, so a shared link shows the same view: `?sublevel=pikmin2:SCx-6&seed=1234ABCD`,
plus parameters like `&judge=judge2&holeOdds=1`. See [Links](#links) for the full list.

The page is in English and Japanese (日本語). It follows the browser's language; the button in the
corner switches, and `lang=ja` or `lang=en` in a link picks one. Treasures, teki and caves use
their in-game names in either language. Hover over or tap an icon on the map to see what it is.

**Advanced options** brings over much of the CaveGen GUI. **Reset all options** at its bottom puts
every option there back to its default (the map options, view, screen, game version, ‹ › step,
judge and seed search fields).

- **Objects**, **View**, **Generation details** and **Scores**: hide treasures (or only the
  fully buried ones, as CaveGen's `-drawNoBuriedItems`: depth at least its height), teki, plants
  (by what the object is, not its spawn spot: a Clover in an easy teki spot is a plant, a
  Bomb-rock in a plant spot is a teki; Candypop Buds, Pellet Posies and hazards count as teki),
  gates, gate HP (written on each gate) or exits; show only one landing or comedown view,
  the landing and comedown outlines, water, a grid and the treasure gauge; and draw spawn points (with Caveripper's markers: a duck for treasures, a leaf
  for plants, rings for easy teki), spawn order (CaveGen's `-drawSpawnOrder`), carry distances
  (`-drawPathDists`), the pod's facing (`-drawPodAngle`), facing directions, the game's unit,
  door, treasure and hole scores, hole odds, teki scores, door links and numbers, waypoints and
  treasure carry paths.
- **QuickGlance** puts CaveGen's colored discs behind what matters (the pod, treasures, the exit,
  Gatling Groinks, Candypop Buds, Onions); **Pretty** draws the vanilla map units as CaveGen's
  pictures of the real floor instead of radar images. CaveGen took those as screenshots against a
  purple background with the game's spotlight, so `cargo run -p cavegen3-cli --example
  clean_pretty` cleans them before they're converted to WebP in `data/resources/pretty`: it
  removes the purple that shows through, evens out the lighting and each tile set's color, and
  fixes the dark band along each picture's edge, so neighboring tiles blend together.
  Toy and grassy caves have a floor backdrop under the pictures; `--example pretty_backdrops`
  cuts exactly one repeat of the floor texture out of CaveGen's framed backdrop pictures, so it
  tiles without seams, and it's drawn at a fixed size on the floor (40 pixels per map cell).
- **Colossal Caverns options** (shown only for Colossal Caverns): CaveGen's `-ultraRandomizer`,
  `-extraUnits` (Pikmin 251's units too) and `-5onion`. In links and on the command line they're
  suffixes on the name: `colossal+ultra+extra+5onion`. They're checked against CaveGen for 20
  seeds of each and of all three together.
- **Treasure gauge** shades the floor by how high the gauge's needle would be there: yellow
  while it reads below 0.3, orange from 0.3 and red from 0.8, deeper at each step of CaveGen's
  gauge marks. Per the game's code (`OtakaraSensor::calcLevel`, `Radar::Mgr::calcNearestTreasure`)
  the needle reads 0.05 + 0.95 (1 − d/900)² for the nearest treasure, with d the flat distance
  minus the treasure's bounding radius. Treasures carried by teki use the teki's position with no
  extra radius, since teki sizes aren't in the data.
- **Judge**: score the layout with any of CaveGen's judges (`score`, `pod`, `at`, `attk`,
  `cmat`, `key`, `colossal`, `mapunitcount`), or with `judge2`, a refit Pay off Debt judge
  (see [judge2](#judge2)) that also lists the treasures a runner likely skips.
- **Seed search**: test thousands of seeds (counting up from the seed, random, or game-RNG
  steps) and list the best by the judge, with each one's rank among the seeds tested, or the
  seeds matching a [Caveripper-style query](https://github.com/mayabyte/caveripper/blob/main/QUERY.md)
  such as `hole carry dist < 1000`, with the share that matched (Caveripper's `stats`). **Count**
  tallies how many of something each seed has (CaveGen's `-count`), e.g. `minihoudai` or
  `treasure`, and shows the distribution. Click a seed to open it; the search pauses while it
  draws.
- **CaveInfo**, below the map, laid out like Caveripper's caveinfo: the pod, exit and gates,
  the limits, a box per spawn group with each teki's minimum and weight (`x2 w10`), the
  treasures with their value and carry counts, and the map units' radar images.

Every option has a tooltip saying what it does.

The map pane keeps its size: the mouse wheel, a trackpad pinch, two fingers, the − / + buttons
or a double-click zoom about the pointer, zooming out shrinks the map against a dark background,
and dragging moves it anywhere, past the edges too. **Save image** saves the whole map.

**Landing outline** marks what's on screen when you land, and **Landing view only** shows just
that, turned as on screen. Each comes in three versions, since which way the camera faces depends
on whether you press L and which captain you play as:

- **(pod)**, white: after pressing L, which turns the camera behind the captain toward the cursor,
  the way the pod faces. Speedrunners mostly do this before the screen fades in.
- **(Olimar)**, red, and **(Louie)**, blue: without pressing L. Each floor starts both captains'
  cameras at `camera_angle` in `/user/Kando/aiConstants.txt` (290°, looking toward 110°), with
  the captains facing 0° (+Z), since caves have no map rotation (`setupFloatMemory`). The cave
  then makes the active captain the player, and `CameraMgr::changePlayerMode` centers the camera
  behind him only when that switches from Olimar. So as Olimar the camera looks toward 110° and
  as Louie toward 0°, on every floor, whichever way the pod faces (0° points down the map, 90°
  to the right). Checked against a speedrun
  that often doesn't press L: Louie on White Flower Garden 2 and Hole of Beasts 4, Olimar on
  Subterranean Complex 3 and Frontier Cavern 1, each within a few tens of degrees by eye.

In a link, `view=pod`, `view=olimar`, `view=louie` or `view=comedown` picks the view (the old
`landing=1` and `comedown=1` mean `view=pod`). The landing views use the game's "Far(Low)" camera settings
(`/user/Nishimura/Camera/caveCameraParms.txt`: 900 units back, 25° down, a 26° field of view),
looking the way the pod faces from just behind it, where the captain lands. The floor in view is
a trapezoid from about 330 units behind the pod to about 1,100 ahead, about 1,200 wide at the far
edge on a 4:3 screen (1,600 on 16:9; pick the screen in Advanced options). These numbers were
fitted to speedrun videos whose seeds were recovered from the video (Emergence Cave 1 and Hole of
Beasts 1, three runners): there the pod sits a little above the middle of the screen while the
Pikmin pour out. It's accurate to roughly a tenth of the screen, not to the pixel.

**Comedown outline** (yellow) marks what's on screen earlier, while the sublevel's name is up and
the pod comes down: the camera of the cutscene that starts each floor, `s0B_cv_coursein`
(`/user/Mukki/movie/s0B_cv_coursein/demo.szs`). Its first frame looks almost straight down from
1,321 units above the pod, with a 74° vertical field of view and the picture turned so the pod
faces down the screen, a little to the right. The view holds still until the name fades, then
the cutscene cuts to a low shot of the Pikmin and the pod lands. On the floor that's a rectangle
about 2,000 units tall and 2,660 wide on 4:3 (3,560 on 16:9), centered on the pod and turned
about 19° from its facing. Checked against Emergence Cave 1 in two runs: treasures in view land
within a pixel or two of where this camera puts them. The map grows to fit the outlines.
**Comedown view only** shows just that part of the floor, turned as it is on screen. Only one
of the four views can be on at a time.

**Comedown-visible only** (under View, next to Comedown view only) draws only the objects the game shows while the pod comes down:
treasures (a buried one as its mound of dirt), gates, the hole or geyser, Onions, the pod,
plants, and fire, electric and gas hazards. The cave intro cutscene draws no other teki, so
enemies, eggs and Candypop Buds, and the treasures they carry, are left off. In a link it's `comedownVisible=1`. The evidence (the
cutscene's draw flags in the game files, the decomp and run videos) is in
[docs/COMEDOWN_VISIBILITY.md](docs/COMEDOWN_VISIBILITY.md).

The seed buttons can step through the game's RNG instead of counting by one (CaveGen's
`-consecutiveSeeds`); the seed search and the aggregator offer the same.

### Hole odds

**Hole odds** (under Scores in the advanced options, `holeOdds=1` in a link) is for Challenge
Mode, where the seed isn't known: it writes on each alcove and dead end the chance that the hole
(or the geyser, on a final floor) is there, given everything else on the shown map.

The game places the exit right after the pod, before any teki or treasure: in an empty alcove or
dead end, picked at random with weight sqrt(unit score) + 10 (the green hole score). Everything
placed afterwards had one spot fewer to choose from, so each spot's weight is multiplied by how
likely the rest of the map is with the exit there (Bayes' rule):

- Spots holding something else can't have it.
- Hard and special teki pick uniformly among their spots at least 200 or 150 from the exit: one
  that close rules a spot out, and an exit that leaves them fewer spots makes the teki seen likelier.
- Treasures are drawn one at a time, weighted, from the empty room treasure spots and item
  alcoves. An exit in an item alcove takes it out of the draw, so an empty alcove the treasures
  passed up is likelier to hold it. This is worked out exactly for the whole set of treasures.
- Cap teki go into item alcoves after the treasures. Which alcoves they took is treated as random
  (the game goes in unit order, which you can't see while playing), so an exit alcove leaves them
  one fewer; where they come with filler, every item alcove they left empty must hold the exit.
- Gates go first in front of item alcoves holding a treasure, the exit or a grounded cap teki,
  then on each room's lowest-scored door, then on room doors weighted towards low scores, then
  anywhere. The chance of the whole set of gates is worked out for each spot, so a gate in front
  of an alcove that looks empty usually puts the exit there.

Checked against the generator over every Challenge Mode floor: the real exit is never ruled out,
and the odds are calibrated (the real exit gets 77% on average, as predicted, against 55% from
the hole weights alone). Story floors get no odds: there the best score always wins. The code is
`crates/cavegen3/src/hole_odds.rs`; the CLI draws it too (`--show holeOdds`).

### Links

The page keeps its link up to date as options change. A link holds only what isn't at its
default, so plain links stay short and older links keep working. Opening a link that names any
of these parameters sets every option from the link, using the default for anything it leaves
out (the link wins over the options saved in this browser); the bare page, or one with only
`lang`, uses the saved options. Unknown parameters are kept, and invalid values are ignored
(the option stays at its default).

| Parameter | Values | Default | What it sets |
|---|---|---|---|
| `sublevel` | `game:CAVE-n`, e.g. `pikmin2:SCx-6`, `251:AT-2`, `pikmin2:colossal+ultra+extra+5onion` | the first cave | Game, cave and sublevel (and Colossal Caverns options) |
| `seed` | 8 hex digits (16 with `rng=switch`) | random | Seed |
| `rng` | `switch` | GameCube/Wii | Game version |
| `judge` | a judge's name (`score`, `pod`, `judge2`, `at`, `attk`, `cmat`, `key`, `colossal`, `mapunitcount`) or `none` | none | Judge |
| `view` | `pod`, `olimar`, `louie`, `comedown` | the whole map | Landing or comedown view only (`landing=1` and `comedown=1` are old names for `view=pod`) |
| `screen` | `16:9`, `4:3` | `16:9` | Screen shape for those views |
| `step` | `c` (±1), `g` (game RNG) | `c` | What the ‹ › buttons do |
| `water` | `0`, `1` | `1` | Water shading |
| map options | `0`, `1` | see below | Each Objects, View, Generation details and Scores box, by its key |
| `tests` | 1 to 100000000 | `10000` | Seed search: seeds to test |
| `searchMode` | `c` (up from the seed), `r` (random), `g` (game RNG) | `c` | Seed search: which seeds |
| `keep` | 1 to 500 | `20` | Seed search: how many to list |
| `query` | a Caveripper query | empty | Seed search: query |
| `count` | what to count | empty | Seed search: count |
| `lang` | `en`, `ja` | the browser's language | Language |
| `embed` | `1` | off | Compact page for embedding (below) |

The map option keys (on by default: `treasures`, `teki`, `plants`, `gates`, `gateHealth`, `exits`;
off by default: the rest) are `treasures`, `hideBuried`, `teki`, `plants`, `gates`, `gateHealth`,
`exits`, `comedownVisible`, `landingBox`, `landingBoxOlimar`, `landingBoxLouie`, `comedownBox`,
`quickGlance`, `pretty`, `grid`, `gauge`, `spawnpoints`, `spawnOrder`, `pathDists`, `podAngle`,
`angles`, `doorIds`, `doorLinks`, `waypoints`, `paths`, `unitScores`, `spawnScores`, `holeOdds`,
`tekiScores` and `doorScores`, the same names as the command line's `--show`. For example,
`?sublevel=pikmin2:SH-6&seed=EA055864&judge=judge2&view=olimar&treasures=0&grid=1`.

### Aggregator

`aggregator.html` recreates CaveGen's Aggregator: it generates many seeds of a sublevel, groups
the ones that look alike, and draws each group with how often each treasure, teki, gate and exit
spawned at each spot. Seeds can be grouped by the whole layout (CaveGen's default), the rooms
only, or the first room placed, as in CaveGen, or by **landing view**: what the camera shows when
you land: the map units in view (the default). Find the group that matches your landing to see where
the treasures probably are; a floor usually has a few dozen of these groups. Gray cells show how often other map
units were there. **Comedown-visible only** leaves off what the game doesn't draw while the pod
comes down (teki other than plants and hazards), as on the main page, and is kept in the link (`comedownVisible=1`) and
passed on to the example seed links.

Rotations don't split groups: the same arrangement turned any way is one group (CaveGen only
lined up the first room's rotation). Landing groups are turned so the camera faces up. Map
units that look the same after a quarter or half turn count as the same in any of those
rotations: the aggregator checks each unit's shape, doors and water, and the page checks its
radar image. In vanilla Pikmin 2 these include the four-way junctions, the cross rooms (like
Frontier Cavern's four-way room) and straight hallways. Their spawn points don't always line up
after a turn, so a group with such a room overlays the spawn spots of each way it was turned.

### CMAL guide

`cmal/` is a static page for CMAL runners (Challenge Mode, all levels): where the key and the exit
can be on each Challenge Mode floor, with spot maps for the fixed-layout floors. It was made once
from generated layouts; the page and its map pictures are checked in as they are, with no build step.

### Breeding Ground 2 guide

`breeding-ground/` is a one-page guide for Challenge Mode runners on where the hole is on
Breeding Ground floor 2 (CH26-2). The floor is always three rooms and eight gated alcoves; the
game numbers the alcoves by door order, places the hole first, then the key and gold medal, then
five Candypop Buds into the first free alcoves in that order. So the one alcove with none of them
is the hole whenever a later alcove has a Candypop (49% of layouts), and otherwise it may be an
empty leftover with the hole on a room's corner spot. Like the CMAL guide, the page and its map
pictures are checked in as they are; the numbers come from
`cargo run --release -p cavegen3 --example ch26_2_hole 400000`.

### Suggestion box

`suggest.html` sends suggestions to the same Google Form as the Pikmin WR mirror (the form's
fields are in that page). Its hidden "page" field is `cavegen3/<lang>/<page the visitor came
from>`, so CaveGen3's entries can be told apart in the shared responses sheet.

To embed it in another site, add `embed=1` for a compact version with just the controls and
the map:

```html
<iframe src="https://jhawk4.github.io/CaveGen3/?embed=1&sublevel=pikmin2:SCx-6&seed=1234ABCD"
        width="800" height="700" style="border:0"></iframe>
```

To build it locally:

```
rustup target add wasm32-unknown-unknown
cargo build --release -p cavegen3-web --target wasm32-unknown-unknown
python tools/build_site.py
python -m http.server --directory site
```

GitHub Actions publishes it on every push to `main` (`.github/workflows/pages.yml`).

## Command line

`cavegen3` does everything the web page does from a terminal: layout and aggregator images as
PNG, and CaveInfo, judges, searches, stats and counts as text (or JSON). Build it once:

```
cargo build --release -p cavegen3-cli
```

Then run `target/release/cavegen3` (`cavegen3.exe` on Windows). With no command it draws layouts:

```
cavegen3 SCx-6 1234ABCD                      # one image: output/SCx6_1234ABCD.png
cavegen3 BK-4 -n 100 --seeds r -o bk4        # 100 random seeds into bk4/
cavegen3 SCx-6 1234ABCD --view pod           # what you see when you land, after pressing L
cavegen3 SCx-6 1234ABCD --view louie         # ... as Louie without L (or olimar)
cavegen3 SCx-6 1234ABCD --view comedown      # what you see under the sublevel's name
cavegen3 EC-1 63452B1B --show landingBox,landingBoxOlimar,landingBoxLouie,comedownBox,podAngle --screen 4:3
cavegen3 FC-3 0 --show spawnpoints,doorScores,quickGlance --hide water
cavegen3 251:AT-2 5                          # romhacks take a game prefix
cavegen3 colossal+ultra+5onion 0             # Colossal Caverns options
cavegen3 EC-1 306306F66F0443C4 --rng switch  # a Switch (Pikmin 2 HD) seed
```

| Command | What it does |
|---|---|
| `caves [game]` | Lists the caves and how to name their sublevels. |
| `caveinfo FC-3` | The floor's limits, teki (min, weight, group, what they carry), treasures (value, carry counts), gates, alcove teki and map units. `--json` for the raw data. |
| `judge BK-4 pod 1234ABCD [more seeds]` | Scores seeds with one of CaveGen's judges, or `judge2` (`--rng switch` for Switch seeds). |
| `judge SH-6 judge2 2B1980E4` | judge2 also prints the treasures likely skipped: `2B1980E4  70.84  likely skipped: bey_goma 100%`. |
| `search BK-4 --judge pod -n 100000 --top 10` | Tests seeds in parallel and lists the best, with each one's rank. `--query` keeps matching seeds and reports the share; `--count` adds a distribution; `--images DIR` draws the listed seeds; `--json`. |
| `stats SR-5 "BlackPom = 1"` | The share of seeds matching a query (Caveripper's `stats`). |
| `count SCx-7 minihoudai` | How many of something each seed has, as a distribution (CaveGen's `-count`). |
| `aggregate HoB-2 -n 20000` | CaveGen's aggregator: groups alike seeds and draws a map per group (`--group landing`, `layout`, `rooms` or `first`; `comedown` is the old name for `landing`), with what spawned at each spot and how often. `--comedown-visible` draws only what shows as the pod comes down (no teki but plants and hazards). |
| `options` | Lists the map options for `--show` and `--hide`. |

- Seeds are hex; leave the seed out for a random one. `--seeds c` counts up by one, `g` steps
  the game's RNG (CaveGen's `-consecutiveSeeds`), `r` picks random seeds; `--start` sets where
  `c` and `g` begin. Searches use every CPU core (about 60,000 judged layouts a second).
- `--show` and `--hide` take the web page's map options; treasures, teki, plants, gates, gate
  HP, exits and water are on by default. `--scale 2` doubles the size (1 is 40 pixels per grid
  cell); `--screen 4:3` sets the screen shape for the views and outlines. `--landing` (and its
  old name `--comedown`) is `--view pod`; `comedownBox` now means the comedown outline, and the
  pod's landing outline is `landingBox`.
- `--rng switch` uses the Switch release's generator (64-bit seeds; see
  [Switch](#switch-pikmin-2-hd)) for drawing and `judge`.
- It reads the repository's `data` folder; set `CAVEGEN3_DATA` or `--data` to use another.

### judge2

`judge2` (also `pod2`) is a Pay off Debt judge refit against timed Pay off Debt runs; it is not
part of CaveGen. CaveGen's `pod` judge assumes every counted treasure is collected. judge2 takes
the same parts (built by the `pod` code) for every choice of which counted treasures the runner
takes: all subsets when there are up to 4, otherwise taking all and skipping each one alone.
Each choice scores

```
1.22 walking + 0.78 carry + 0.60 hazard + 0.58 gate + 0.54 Glutton's Kitchen adjustments
  + 10 s per treasure taken + missing pokos / 2  [+ 100 s if SH-6's lens is taken and its carry route crosses water]
```

with no credit for bug pokos or optional treasures (runners take neither in practice). The
score is the choices' scores averaged with weights exp(−score / 5 s), so a treasure that isn't
worth its trip counts as likely skipped; the weights are also the chances of each choice. It
works wherever `pod` does and uses `pod`'s sublevel setup.

```
cavegen3 judge SH-6 judge2 2B1980E4 29698334
cavegen3 search SH-6 --judge judge2 -n 100000 --top 10
```

In the library, `JhawkJudge::new(JudgeType::Judge2, caveinfo)` scores with `judge`, and
`judge2(&layout)` returns the score with every choice and `skip_chances()`. The web page's judge
list has it too, and shows the treasures likely skipped (10% or more) under the score. It is
slower than `pod` by about the number of choices (one `pod`-like pass each, up to 16).

## In-game names

`data/resources/names.json` maps internal names to the names the game shows, in English and
Japanese: every treasure and exploration kit item (`ahiru` → Rubber Ugly / 天下一ブサイク),
every Piklopedia teki (`Kochappy` → Dwarf Red Bulborb / アカコチャッピー), and the Pikmin 2
caves. It was built by `tools/extract_names.py` from the game's own message tables
(`message/mesRes_eng.szs` and `mesRes_jpn.szs`), using the message numbering in the game's
Piklopedia code. Objects with no Piklopedia entry (eggs, bomb-rocks, gas pipes and the like),
and the "(small)", "(withered)" and "(green)" variant labels, are our wording and marked
`"unofficial"` where they stand alone. Romhacks reuse the vanilla names; their own new
treasures and teki show their internal names.

## Status

| Milestone | State |
|---|---|
| 1. Repo, bundled data, RNG and math, Caveripper as a test reference | Done |
| 2. New generator matching CaveGen and Caveripper | Done |
| 3. Waypoints, judge, queries and parallel search (library) | Done |
| 4. Rendering and the full CLI (generate, caveinfo, judge, search, stats, count, aggregate) | Done |
| 5. Web page | Done (layouts, map overlays, judges, seed search, CaveInfo, aggregator) |
| 6. Discord bot | Planned |

## Layout

| Path | What it is |
|---|---|
| `crates/cavegen3` | The core library. |
| `crates/cavegen3-web` | The library compiled to WebAssembly for the web page. |
| `crates/cavegen3-cli` | The `cavegen3` command, which saves layouts as PNG images. |
| `crates/missing-treasure-analysis` | Odds and seed hunts for maps that close early and miss a treasure or boss (see its README). It uses the core library's `internals` feature, which is off in normal builds. |
| `crates/caveripper-ref` | Caveripper's library with our fixes, kept only as a test reference. |
| `web/` | The web page. |
| `data/assets/<game>` | Game data, one folder per game. |
| `data/resources` | The cave list, fonts, icons and judge tables. |
| `tools/` | Scripts for importing romhack data, checking it and building the web page. |
| `testdata/` | Expected output from CaveGen, used by the tests. |
| `reference/` | Values from the game's RNG and square root, used by the tests. |

## Building and testing

Needs stable Rust (the toolchain is pinned in `rust-toolchain.toml`).

```
cargo test --release
```

What the tests check:

- `crates/cavegen3/tests/cavegen_expect.rs`: CaveGen3's layouts match CaveGen's output for
  16,400 vanilla layouts, 100 Colossal Caverns layouts, about 8,000 Pikmin 251 and New Year
  layouts and 3,780 Lands of Torture layouts. A handful of romhack sublevels where CaveGen and
  Caveripper disagree are listed there and skipped; CaveGen3 follows Caveripper on them.
- `crates/cavegen3/tests/vs_reference.rs`: CaveGen3 and Caveripper produce identical layouts
  (units, scores, door scores, and every object's exact position) for 600 seeds of every
  floor of every game. Set `VS_REFERENCE_SEEDS` for more. Caveripper can't read two Lands of
  Torture files that are missing a `{` (the game treats braces as whitespace), so Bulblax
  Kingdom and Cavern of Chaos floor 10 are checked only against CaveGen. Nor can it read
  three Piki 2 caves and five of each Hallow's Haunt difficulty's, whose files have quirks the
  game reads through (listed in the test); those are checked by generating them, not against
  another generator.
- `crates/cavegen3/tests/parse_vs_reference.rs`: both parse every included cave identically.
- `crates/cavegen3/tests/waypoints_vs_reference.rs`: waypoint graphs and carry paths match.
- `crates/cavegen3/tests/query_vs_reference.rs`: queries give the same answers on every seed tested.
- `crates/cavegen3/tests/jhawk_judge_vs_cavegen.rs`: 72,500 judge scores match CaveGen.
- `crates/cavegen3/tests/judge2.rs`: judge2 scores and skip chances for fixed seeds, from the
  program it was fitted with (16,308 layouts of the 54 Pay off Debt sublevels matched exactly).
- `crates/cavegen3/tests/hole_odds.rs`: over every Challenge Mode floor, hole odds add up to 1,
  sit only on empty alcoves and dead ends clear of hard and special teki, never rule out the real
  hole or geyser, are calibrated, and beat the hole weights alone; story floors get none.
- `crates/cavegen3/tests/switch.rs`: every vanilla sublevel generates 200 Switch layouts without
  error. `rng.rs`'s tests check the Switch stream against musl's formula, `advance`, `jump`, and
  the f32 rounding of `randFloat` and `randInt`.
- `crates/caveripper-ref/tests`: the reference passes CaveGen's expect tests and 72,500
  judge scores.

`cargo run --release -p cavegen3 --example bench` times both generators on every floor.

## Credits and license

CaveGen3's code is MIT-licensed (see `LICENSE`). Parts of it are ported from Caveripper by
mayabyte and contributors, also MIT; see `THIRD_PARTY_NOTICES.md`. Generation behavior follows
JHawk's CaveGen and the [pikmin2 decompilation](https://github.com/projectPiki/pikmin2).

The game data in `data/assets` is not covered by that license. Pikmin 2 is © Nintendo; its files
are included so the tools work without extracting a copy of the game. Romhack files belong to
their authors and are included with their permission. The fonts in `data/resources` are under
the SIL Open Font License, and the special icons there come from Caveripper's repository.
