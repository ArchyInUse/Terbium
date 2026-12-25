SECTION "ld_hl_sp_e8_clears_zero_and_subtract", ROM0[$0000]

    ld sp, $FFFF
    sub a, a
    ld hl, sp+1
