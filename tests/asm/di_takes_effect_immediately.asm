SECTION "di_takes_effect_immediately", ROM0[$0000]

    jp main
    ds $40 - @, 0
    ld a, $40
    ld [hl+], a
    reti
    ds $48 - @, 0
    ld a, $48
    ld [hl+], a
    reti
    ds $50 - @, 0
    ld a, $50
    ld [hl+], a
    reti
    ds $58 - @, 0
    ld a, $58
    ld [hl+], a
    reti
    ds $60 - @, 0
    ld a, $60
    ld [hl+], a
    reti
    ds $68 - @, 0
main:
    ld sp, $D000
    ld hl, $C000
    xor a, a
    ldh [$FF0F], a
    ld a, $01
    ldh [$FFFF], a
    ei
    nop
    di
    ldh [$FF0F], a
    nop
    ld b, $77
