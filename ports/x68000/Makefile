CC = /opt/elf2x68k/bin/m68k-xelf-gcc
CFLAGS = -O2 -m68000 -Wall -Wextra -Wno-unused-parameter -specs=utf8.specs -finput-charset=UTF-8 -fexec-charset=UTF-8
LDFLAGS = -specs=utf8.specs

SRC_DIR = src
BUILD_DIR ?= ../../build/x68000/obj
OUT ?= ../../build/x68000/obj/MNADVDEM.X

SRCS = $(SRC_DIR)/main.c $(SRC_DIR)/story.c $(SRC_DIR)/render.c $(SRC_DIR)/audio.c $(SRC_DIR)/save.c $(SRC_DIR)/input.c
OBJS = $(patsubst $(SRC_DIR)/%.c,$(BUILD_DIR)/%.o,$(SRCS))

all: $(OUT)

$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

$(BUILD_DIR)/%.o: $(SRC_DIR)/%.c | $(BUILD_DIR)
	$(CC) $(CFLAGS) -c $< -o $@

$(OUT): $(OBJS)
	$(CC) $(CFLAGS) $(OBJS) -o $@ $(LDFLAGS)

clean:
	rm -rf $(BUILD_DIR)
