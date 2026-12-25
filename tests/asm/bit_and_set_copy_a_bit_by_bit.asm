SECTION "bit_and_set_copy_a_bit_by_bit", ROM0[$0000]

    ld a, $A5
    bit 0, a
    jr z, skip0
    set 0, c
skip0:
    bit 1, a
    jr z, skip1
    set 1, c
skip1:
    bit 2, a
    jr z, skip2
    set 2, c
skip2:
    bit 3, a
    jr z, skip3
    set 3, c
skip3:
    bit 4, a
    jr z, skip4
    set 4, c
skip4:
    bit 5, a
    jr z, skip5
    set 5, c
skip5:
    bit 6, a
    jr z, skip6
    set 6, c
skip6:
    bit 7, a
    jr z, skip7
    set 7, c
skip7:
