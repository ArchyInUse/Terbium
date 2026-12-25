SECTION "ldh_n8_store_and_load", ROM0[$0000]

    ld a, $42
    ldh [$FF80], a
    ld a, $00
    ldh a, [$FF80]
