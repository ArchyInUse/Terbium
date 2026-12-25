SECTION "cb_every_register", ROM0[$0000]

    ld hl, $C000
    ld b, $12
    ld c, $34
    ld d, $56
    ld e, $78
    ld a, $9A
    ld [hl], $BC
    swap b
    swap c
    swap d
    swap e
    swap [hl]
    swap h
    swap l
    swap a
