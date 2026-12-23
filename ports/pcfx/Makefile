V810GCC ?= /opt/v810-gcc/v810-gcc
LIBERIS ?= /opt/pcfx-toolchain/liberis
CC      := $(V810GCC)/bin/v810-gcc
LD      := $(V810GCC)/bin/v810-ld
OBJCOPY := $(V810GCC)/bin/v810-objcopy

OBJ_DIR := ../../build/pcfx/obj
CFLAGS  := -O2 -std=gnu99 -Wall -Wextra -mv810 -msda=256 -mprolog-function -I$(V810GCC)/include -I$(V810GCC)/v810/include -Isrc
LDFLAGS := -T $(LIBERIS)/ldscripts/v810.x -L$(V810GCC)/lib -L$(V810GCC)/v810/lib -L$(V810GCC)/lib/gcc/v810/4.9.4 $(V810GCC)/v810/lib/crt0.o
LIBS    := -leris -lc -lsim -lgcc

SRCS := src/main.c src/cdio.c src/audio.c src/bram.c src/story.c src/render.c
OBJS := $(patsubst src/%.c,$(OBJ_DIR)/%.o,$(SRCS))

all: $(OBJ_DIR)/mnadv_pcfx.bin

$(OBJ_DIR)/%.o: src/%.c src/data_toc.h
	mkdir -p $(OBJ_DIR)
	$(CC) $(CFLAGS) -c $< -o $@

$(OBJ_DIR)/mnadv_pcfx.elf: $(OBJS)
	$(LD) $(LDFLAGS) $(OBJS) $(LIBS) -o $@ -Map $(OBJ_DIR)/mnadv_pcfx.map

$(OBJ_DIR)/mnadv_pcfx.bin: $(OBJ_DIR)/mnadv_pcfx.elf
	$(OBJCOPY) -O binary $< $@
	ls -la $@

clean:
	rm -rf $(OBJ_DIR)/*.o $(OBJ_DIR)/mnadv_pcfx.elf $(OBJ_DIR)/mnadv_pcfx.bin $(OBJ_DIR)/mnadv_pcfx.map
