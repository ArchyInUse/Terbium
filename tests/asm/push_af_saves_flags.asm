SECTION "push_af_saves_flags", ROM0[$0000]

    ld sp, $D000
    ld a, $FF
    ld b, $01
    add a, b
    ld a, $77
    push af
    xor a, a
    pop de
