SECTION "loads_leave_flags_alone", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $77
    ld hl, $C000
    ld [hl], a
    ld c, [hl]
    ld [hl+], a
    ld de, $1234
