SECTION "ld_r8_n8_every_register", ROM0[$0000]

    ld hl, $C010
    ld [hl], $99
    ld b, $01
    ld c, $02
    ld d, $03
    ld e, $04
    ld h, $05
    ld l, $06
    ld a, $07
