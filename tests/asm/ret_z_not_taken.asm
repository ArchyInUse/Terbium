SECTION "ret_z_not_taken", ROM0[$0000]

    ld sp, $D000
    call routine
    jr done
routine:
    ld a, $01
    or a, a
    ret z
    ld c, $11
    ret
done:
    nop
