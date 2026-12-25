SECTION "rst_00", ROM0[$0000]

    inc d
    ld a, d
    cp a, 2
    jr z, done
    ld sp, $D000
    rst $00
done:
    nop
