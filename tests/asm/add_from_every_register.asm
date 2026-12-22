SECTION "add_from_every_register", ROM0[$0000]

    ld a, $01
    ld c, $01
    ld d, $02
    ld e, $03
    ld h, $04
    ld l, $05
    add a, c
    add a, d
    add a, e
    add a, h
    add a, l
