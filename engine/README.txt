Kamimashita Engine 0.1.0
========================

The battles of Bakemonogatari Portable (PSP, 2012), played natively on Windows. This program holds no game data:
it reads your own copy of the game.


What you need
-------------

1. Your ISO of the game (NPJH50605).

2. The game's decrypted EBOOT. PPSSPP writes it for you:
   - Open PPSSPP's settings file, memstick/PSP/SYSTEM/ppsspp.ini (or Documents/PPSSPP/PSP/SYSTEM/ppsspp.ini),
     and in its [General] section set
         DumpFileTypes = 1
   - Start the game once in PPSSPP and close it. PPSSPP writes
         memstick/PSP/SYSTEM/DUMP/NPJH50605_EBOOT.BIN
   - Set DumpFileTypes back to 0 if you like.

3. Put the ISO (any name ending in .iso) and NPJH50605_EBOOT.BIN in the folder of kamimashita_engine.exe.


Playing
-------

Double-click kamimashita_engine.exe. A console window opens beside the game: it lists the cards in your hand
and shows errors.

Title (the game's own)
    Enter          START
    Up / Down      choose: New game plays the tutorial battle; Continue and Data install open the main menu
    Z              choose (circle)
    Esc            quit

Main menu (the game's own)
    Left / Right   choose an item; only Single mode works so far
    Z              open it / choose (circle): its Story mode opens the story list, Free battle the start screen
    V              back (cross): closes Single mode, or asks to go back to the title
    Esc            quit

Story list (the game's own)
    Left / Right   choose a story
    Z              play it (circle): asks first, then its first battle
    V              back to the main menu (cross)
    Esc            quit

After a story's battle (the game's own list)
    Up / Down      choose: the next battle (or the same again after a loss), back to the story list,
                   or back to the main menu
    Z              choose it (circle); the last two ask first
    Esc            quit

Yes / no questions (the game's own)
    Up / Down      choose
    Z              answer (circle)
    V              no (cross)
    Esc            quit

Start screen (the engine's own battle list)
    Up / Down      choose a battle
    Z or Enter     play it
    Esc            quit

Your turn
    Left / Right   choose a card (the console lists each card's line)
    Z              play the card (circle)
    X              start a combo with it (square)
    C              a special, when your gauge is full (triangle)

Button prompts (specials and combos)
    Z circle   X square   C triangle   V cross   A L   S R   A and S together L + R

Esc leaves a match. When a match is over, Z goes back to the start screen, or after a story's match
opens the result pages and then the list of what next.


Not in this version
-------------------

The tutorial's lessons, the story's talk parts, the deck editor (its rows in the list after a battle
play on as the first row), the game's menus past the story list (character select, options and the
rest), saves, and the winner's line after a match. You cannot counter the computer's special,
interrupt its card or answer its missed button press yet.
Other gaps and what is not yet checked against the game are listed in the source repository's docs:
docs/release.md and docs/open-checks.md.


Source and license
------------------

https://github.com/vVKamiVv/kamimashita-engine (Mozilla Public License 2.0, see LICENSE).
The movies are decoded with Cisco's OpenH264, built into the program from source through the openh264 crate
(BSD-2-Clause; its notice is in LICENSE-OpenH264.txt). H.264 may be covered by patents in some countries.
Bakemonogatari Portable belongs to its owners; this program is not affiliated with them.
