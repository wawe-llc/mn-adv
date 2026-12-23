ifeq ($(strip $(DEVKITPPC)),)
$(error "DEVKITPPC not set")
endif

CC      := $(DEVKITPPC)/bin/powerpc-eabi-gcc
LD      := $(DEVKITPPC)/bin/powerpc-eabi-ld
OBJCOPY := $(DEVKITPPC)/bin/powerpc-eabi-objcopy

CFLAGS  := -O2 -Wall -Wextra -ffreestanding -nostdlib -mcpu=750 -meabi -mhard-float -msdata=none -mno-sdata -fno-builtin

all: apploader.bin

apploader.o: apploader.c
	$(CC) $(CFLAGS) -c $< -o $@

apploader.elf: apploader.o apploader.ld
	$(LD) -T apploader.ld apploader.o -o $@

apploader.bin: apploader.elf
	$(OBJCOPY) -O binary $< $@

clean:
	rm -f apploader.o apploader.elf apploader.bin
