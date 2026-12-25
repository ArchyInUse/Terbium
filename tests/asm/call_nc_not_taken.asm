SECTION "call_nc_not_taken", ROM0[$0000]

    ld sp, $D000
    ld a, $FF
    ld b, $01
    add a, b
    call nc, routine
    ld c, $11
    jr done
routine:
    inc d
    ret
done:
    nop
