SECTION "call_nc_taken", ROM0[$0000]

    ld sp, $D000
    ld a, $01
    or a, a
    call nc, routine
    jr done
routine:
    inc d
    ret
done:
    nop
