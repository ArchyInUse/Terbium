SECTION "call_z_not_taken", ROM0[$0000]

    ld sp, $D000
    ld a, $01
    or a, a
    call z, routine
    ld c, $11
    jr done
routine:
    inc d
    ret
done:
    nop
