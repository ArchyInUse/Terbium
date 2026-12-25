SECTION "ret_nc_not_taken", ROM0[$0000]

    ld sp, $D000
    call routine
    jr done
routine:
    ld a, $FF
    ld b, $01
    add a, b
    ret nc
    ld c, $11
    ret
done:
    nop
