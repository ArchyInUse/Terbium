SECTION "cp_count_up_loop", ROM0[$0000]

    ld a, $00
loop:
    inc a
    cp a, $05
    jr nz, loop
