.PHONY: all clean

ZCC ?= zcc
BUILD_DIR := ../../build/zxspectrum
SRCS := src/main.c src/audio.c src/render.c

all: mnadv-zx.tap

mnadv-zx.tap: $(SRCS) $(BUILD_DIR)/zx_story.h
	$(ZCC) +zx -O2 -Isrc -I$(BUILD_DIR) $(SRCS) -o mnadv-zx -create-app

clean:
	rm -f mnadv-zx mnadv-zx.tap mnadv-zx_*.bin src/*.o *.o *.lis
