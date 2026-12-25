.PHONY: all clean

ZCC ?= zcc
BUILD_DIR := ../../build/pc88
SRCS := src/main.c src/audio.c src/render.c

all: mnadv-pc88.t88

mnadv-pc88.t88: $(SRCS) $(BUILD_DIR)/pc88_story.h
	$(ZCC) +pc88 -O2 -Isrc -I$(BUILD_DIR) $(SRCS) -o mnadv-pc88 -create-app

clean:
	rm -f mnadv-pc88 mnadv-pc88.t88 mnadv-pc88_*.bin src/*.o *.o *.lis
