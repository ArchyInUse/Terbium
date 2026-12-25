SECTION "call_nz_not_taken", ROM0[$0000]

    ld sp, $D000
    xor a, a
    call nz, routine
    ld c, $11
    jr done
routine:
    inc d
    ret
done:
    nop
