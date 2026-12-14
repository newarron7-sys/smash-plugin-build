Ultimate Mod Menu v2.3.3 by X9!
Super Smash Bros. Ultimate 13.0.5

Installation
Use an existing Skyline-compatible setup with ARCropolis and Smashline.
Close the game. If updating, move your old Ultimate Mod Menu folder out
of ultimate/mods first. Remove the standalone Match Music mod if installed.

Copy the ultimate folder from this ZIP to the root of your SD card or
emulator's sdmc folder. Merge it with the existing ultimate folder.
Check that ultimate/mods/Ultimate Mod Menu contains plugin.nro, info.toml,
config.json and the ui folder. Enable the mod in ARCropolis and restart.

Controls
Press Minus during a match or pause and press R to open the menu.
Use the D-pad to move and A to edit or toggle. L/R changes the selected
player on Player and Power-ups. Press B to back out or Plus/Minus to close.

On the dashboard, each shortcut opens its screen directly.
  Y          Switch Fighter
  ZL         Match Music
  ZR         Stage Select
  X          Extras
  LS Click   Power-ups (press the left stick)
  RS Click   Themes (press the right stick)

Press B on Extras or Power-ups to return to Player. While editing a value,
press A or B to finish before using the shortcuts.

Themes
Press the right stick. Use the D-pad to preview all eight
palettes. Press A to save or B to cancel. The previous Light or Dark
choice carries over. ZR still turns pages in Switch Fighter.

UMM uses its own Inter lettering on the dashboard. Native album and
song panels use the game font, including any pack replacements. Custom names with unsupported characters use
native text. If private textures are unavailable the menu falls back
to native text and the original dark or light layout.

Stage Select
During a local Stock or Stamina match, open UMM and press ZR on
Player, Extras or Power-ups.
Use the D-pad to browse and L/R to change pages. Press B to cancel.
Press A to confirm. Release the button and wait for the normal pause
screen before resuming the match. Let the transition finish
before swapping again. UMM keeps the current song playing through manual
stage swaps, including tracks chosen through Match Music. Automatic
Stage Morph uses the game's normal audio rules. Start with automatic
Stage Morph turned off.

The menu includes the 115 standard stages in their normal forms. Only
choose stages you have installed and own. The base picker does not need
a separate stage pack. Use offline only. Training is excluded.

Custom stages
Keep the stage mod and the compatible CSK Collection plugin it requires
installed. Restart Smash after adding, removing or disabling stages.
UMM scans ultimate/mods for CSK database JSON, ui_stage_db.prcxml,
normal-form stage resource redirects and English XMSBT labels. It reads
the active preset when ARCropolis makes it available. A replacement
keeps its existing slot. Extra slots need a selectable row and a matching
normal-form redirect to a distinct stage load group. Unrecognized routing
plugins can prevent swapping. Binary-only databases and alternate forms
without a normal route are unsupported.

The picker uses standard stage_2 BC7/BC1 previews. If a preview cannot
be loaded, the stage can still appear by name. The picker cannot verify
that every file in a third-party stage is present or safe to load.

Switch fighters
In a Stock or Stamina match, pause while the fighter is standing still
on the ground without an item. Select the player or CPU and press Y.
Use ZL/ZR to change pages. Press A to pick a fighter, choose a costume
and decide what to keep. Confirm the swap before resuming.
On the Costume row use Left/Right or A to cycle. Left from c00 jumps
to the last available costume. The preview uses the selected chara_4
image. If the picture is missing or unsupported, check the slot number.

The 80 supported fighters have c00 through c07 by default. The menu
checks for extra costumes through c99 when the game starts. Restart
after changing mods. Added costumes need a body or recolor, matching
fighter UI files and registration in ui_chara_db.prcxml, CSK character
data or compatible ARCropolis slot directories. Install the skin and its dependencies first.

Custom fighters
Press X on the fighter grid to cycle All, Original and Custom. The
filters appear when the menu finds registered movesets. The costume
number on the left matches character select. The number under Moveset
shows the slot the game loads on the original fighter.

Use a compatible CSK Collection build and install each moveset and
its dependencies. The menu checks the active database during a local
match. It looks for separate roster entries with matching body files,
stock icons and portraits. For plugin movesets, UMM reads matching marker
files in the costume folders. It also supports explicit CSK registrations
and compatible live CSK tables. UMM checks the loaded fighter before
switching. Transformations and costumes sharing
an existing roster entry are not independent picks.

This is a test build for local play on 13.0.5. A custom plugin may rely
on initialization at match start. Test new movesets in a local match
before relying on them. Restart after changing installed mods.

Match Music
Press L from the main pause screen or ZL on Player, Extras or Power-ups.
Choose an album, then press A on a song to play it. L/R changes pages.
B goes back. The Custom album lists added and renamed songs. New tracks
also appear under All and in their series when the mod defines one.

Restart Smash after changing your music mods. Match Music reads CSK
database JSON, standard ui_bgm_db.prcxml entries and XMSBT song titles
in ultimate/mods. The game must have each new track registered.
An audio-only replacement plays under the original song name.
Keep the music mod and its required plugins installed. No audio files
are included.

13.0.4 port (modified version, GPL-3.0)
This copy was changed to run on Smash 13.0.4: src/v1304.rs maps every 13.0.5 offset to 13.0.4
(shifts taken from ARCropolis tools/addresses.toml, ambiguous ranges checked at boot) and all
signature checks go through it. A boot report is written to sd:/ultimate/ultimate_mod_menu_1304.txt.
