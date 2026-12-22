SECTION "jp_absolute_skips", ROM0[$0000]

    jp skip
    ld a, $FF
skip:
    ld a, $01
