SECTION "ccf_clears_carry_when_set", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ccf
