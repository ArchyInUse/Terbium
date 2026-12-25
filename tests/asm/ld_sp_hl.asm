SECTION "ld_sp_hl", ROM0[$0000]

    sub a, a
    ld hl, $C123
    ld sp, hl
