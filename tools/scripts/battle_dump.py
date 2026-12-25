# SPDX-License-Identifier: MPL-2.0
"""Print the game's battle setups and the decks they deal from (docs/battle-flow.md).

Usage: battle_dump.py BAKEDATA [CH:BT | other:N]

BAKEDATA is the patch tool's BakeData folder (work/EBOOT_dec.BIN, extract_CPK/rom). Without a battle, lists all
28 setups; with one, also prints both decks: each card's line (absolute number in the speaker's line file), power,
gauge cost, type and text.
"""
import glob, struct, sys

F = 0xC0  # EBOOT file offset - address
CHR = ['KYM', 'HTG', 'MYO', 'NAD', 'TUB', 'KAN', 'BLK', 'MEM', 'SNB', '-', 'KRN', 'TUK']  # battle index
LINES = [14294, 14285, 14300, 14303, 14310, 14288, 14281, 14297, 14306, 0, 14291, 14313]
TEXT = [14272, 14269, 14274, 14275, 14277, 14270, 14268, 14273, 14276, 0, 14271, 14278]
SYSTEM = {0: 54, 5: 47}  # FUN_0004d0cc: system lines before the deck lines (default 45)
STORY_DECKS = [14293, 14284, 14299, 14302, 14309, 14287, 14280]  # talk db slots 11-17
OTHER_DECKS = [14290, 14312, 14296, 14305]  # talk db slots 18-21


def main(data, pick=None):
    eb = open(f'{data}/work/EBOOT_dec.BIN', 'rb').read()
    rom = lambda i: open(glob.glob(f'{data}/extract_CPK/rom/ID{i:05d}.*')[0], 'rb').read()
    deck_map = struct.unpack_from('<48i', eb, 0x176DEC + F)  # [ch * 4 + bt] = (file, column)
    setups = [(f'{c}:{b}', 0x14D308 + c * 0x4A0 + b * 0x128) for c in range(6) for b in range(4)]
    setups += [(f'other:{k}', 0x14EEC8 + k * 0x128) for k in range(4)]

    def deck(fid, col):
        d = rom(fid)
        return [struct.unpack_from('<h', d, 4 + r * 40 + col * 2)[0] - 1 for r in range(30)]

    def story_deck(ch, bt):  # FUN_0004c988
        f, col = deck_map[2 * (ch * 4 + bt)], deck_map[2 * (ch * 4 + bt) + 1]
        return deck(STORY_DECKS[f], col) if 0 <= f < 7 and col >= 0 else None

    def show(c, cards):
        L, T = rom(LINES[c]), rom(TEXT[c])
        texts, o = [], 4
        for _ in range(struct.unpack_from('<I', T)[0]):
            n = struct.unpack_from('<I', T, o)[0]
            texts.append(T[o + 4:o + 4 + n].decode('utf-16le').rstrip('\0'))
            o += 4 + n
        for k, rel in enumerate(cards):
            if rel < 0:
                print(f'    {k:2}: -')
                continue
            i = rel + SYSTEM.get(c, 45)
            r = L[4 + i * 0x7E:4 + (i + 1) * 0x7E]
            s = lambda off: struct.unpack_from('<h', r, off)[0]
            t = texts[s(8) - 1] if 0 < s(8) <= len(texts) else ''
            print(f'    {k:2}: {CHR[c]} {i:3} power {s(0x16):3} cost {s(0x1A):5} type {s(0x20)} {t.replace(chr(10), " ")}')

    for tag, a in setups:
        w = struct.unpack_from('<14i', eb, a + F)
        if pick and tag != pick:
            continue
        print(f'{tag:8} {CHR[w[2]]} vs {CHR[w[3]]}  mode {w[0]} human side {w[1]}  w4-6 {w[4:7]}'
              f'  chapter {w[7]} other {w[8]} battle {w[9]}{"  tutorial" if w[10] else ""}')
        if not pick:
            continue
        ch, other, bt = w[7], w[8], w[9]
        if other >= 0:  # FUN_000170f8: the player's own deck, opponent from FUN_0004cba0
            mine, theirs = None, deck(OTHER_DECKS[other], 0)
        else:  # chapter 0 (the tutorial) deals the player battle + 1's deck; later chapters use the player's own
            mine, theirs = (story_deck(ch, bt + 1) if ch == 0 else None), story_deck(ch, bt)
        for side, cards in ((0, mine), (1, theirs)):
            print(f'  side {side} deck:' + ('' if cards else " the player's own deck (save data)"))
            if cards:
                show(w[2 + side], cards)


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8')
    main(*sys.argv[1:])
