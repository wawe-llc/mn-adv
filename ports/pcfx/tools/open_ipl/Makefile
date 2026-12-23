V810GCC ?= /opt/v810-gcc/v810-gcc
CC      := $(V810GCC)/bin/v810-gcc
AS      := $(V810GCC)/bin/v810-as
LD      := $(V810GCC)/bin/v810-ld
OBJCOPY := $(V810GCC)/bin/v810-objcopy
CFLAGS  := -O2 -std=gnu99 -Wall -mv810 -I$(V810GCC)/include -fno-builtin
LDFLAGS := -T ipl.ld

OUT_ROM := ../../../../build/pcfx/emu/pcfx-open-ipl.rom

all: $(OUT_ROM)

ipl_start.o: ipl_start.S
	$(AS) ipl_start.S -o ipl_start.o

ipl_main.o: ipl_main.c
	$(CC) $(CFLAGS) -c ipl_main.c -o ipl_main.o

ipl.elf: ipl_start.o ipl_main.o ipl.ld
	$(LD) $(LDFLAGS) ipl_start.o ipl_main.o -L$(V810GCC)/lib -L$(V810GCC)/lib/gcc/v810/4.9.4 -leris -lgcc -o ipl.elf

$(OUT_ROM): ipl.elf
	mkdir -p $(dir $(OUT_ROM))
	$(OBJCOPY) -O binary --gap-fill=0xFF ipl.elf $(OUT_ROM).tmp
	python3 -c 'd=open("$(OUT_ROM).tmp","rb").read(); assert len(d)<=1048576, len(d); open("$(OUT_ROM)","wb").write(d.ljust(1048576, b"\xff"))'
	rm -f $(OUT_ROM).tmp
	ls -la $(OUT_ROM)

clean:
	rm -f ipl_start.o ipl_main.o ipl.elf $(OUT_ROM)
