SECTION "call_z_taken", ROM0[$0000]

    ld sp, $D000
    xor a, a
    call z, routine
    jr done
routine:
    inc d
    ret
done:
    nop
