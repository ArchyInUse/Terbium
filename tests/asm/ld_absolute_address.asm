SECTION "ld_absolute_address", ROM0[$0000]

    ld a, $5A
    ld [$C123], a
    ld a, $00
    ld a, [$C123]
