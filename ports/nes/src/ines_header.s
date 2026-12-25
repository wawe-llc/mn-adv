; iNES header for MMC3 (Mapper 4), 256 KB PRG-ROM, 8 KB CHR-ROM, Battery SRAM
.segment "MYHEADER"
        .byte "NES", $1A
        .byte 16        ; 16 x 16 KB PRG = 256 KB
        .byte 1         ; 1 x 8 KB CHR = 8 KB
        .byte $42       ; Mapper 4 low nibble (0x40) | Battery SRAM (0x02), horizontal mirroring
        .byte $00       ; Mapper 4 high nibble (0x00)
        .res 8, 0
