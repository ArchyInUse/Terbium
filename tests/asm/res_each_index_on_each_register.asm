SECTION "res_each_index_on_each_register", ROM0[$0000]

    ld b, $FF
    res 0, b
    ld c, $FF
    res 1, c
    ld d, $FF
    res 2, d
    ld e, $FF
    res 3, e
    ld h, $FF
    res 4, h
    ld l, $FF
    res 5, l
    ld [hl], $FF
    res 6, [hl]
    ld a, $FF
    res 7, a
