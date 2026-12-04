        LDX #$00
OUTER   LDY #$00
INNER   INY
        CPY COUNT
        BCS NEXT
        LDA DATA,Y
        CMP DATA-1,Y
        BCS INNER
        PHA
        LDA DATA-1,Y
        STA DATA,Y
        PLA
        STA DATA-1,Y
        JMP INNER
NEXT    INX
        CPX COUNT
        BCC OUTER
        RTS
