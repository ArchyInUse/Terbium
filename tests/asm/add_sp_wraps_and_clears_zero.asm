SECTION "add_sp_wraps_and_clears_zero", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld sp, $FFFF
    add sp, $01
