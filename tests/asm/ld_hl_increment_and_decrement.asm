SECTION "ld_hl_increment_and_decrement", ROM0[$0000]

    ld hl, $C000
    ld a, $11
    ld [hl+], a
    ld a, $22
    ld [hl+], a
    ld a, $33
    ld [hl-], a
    ld a, [hl-]
