SECTION "inc_dec_r16_leave_flags_alone", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld de, $0000
    dec de
    ld bc, $00FF
    inc bc
