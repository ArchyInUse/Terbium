SECTION "rst_every_vector", ROM0[$0000]

    jp start
    ds $08 - @, 0
    ld a, $08
    ld [hl+], a
    ret
    ds $10 - @, 0
    ld a, $10
    ld [hl+], a
    ret
    ds $18 - @, 0
    ld a, $18
    ld [hl+], a
    ret
    ds $20 - @, 0
    ld a, $20
    ld [hl+], a
    ret
    ds $28 - @, 0
    ld a, $28
    ld [hl+], a
    ret
    ds $30 - @, 0
    ld a, $30
    ld [hl+], a
    ret
    ds $38 - @, 0
    ld a, $38
    ld [hl+], a
    ret
start:
    ld sp, $D000
    ld hl, $C000
    rst $38
    rst $30
    rst $28
    rst $20
    rst $18
    rst $10
    rst $08
