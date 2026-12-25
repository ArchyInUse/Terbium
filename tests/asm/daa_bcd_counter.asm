SECTION "daa_bcd_counter", ROM0[$0000]

    ld b, 100
    xor a, a
loop:
    add a, 1
    daa
    dec b
    jr nz, loop
