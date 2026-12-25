.PHONY: all clean

ZCC ?= zcc
SRCS := src/main.c src/story.c src/save.c src/audio.c src/render.c

all: MNADVMSX.COM

MNADVMSX.COM: $(SRCS)
	$(ZCC) +msx -subtype=msxdos -O2 -Isrc $(SRCS) -o MNADVMSX.COM -create-app

clean:
	rm -f MNADVMSX.COM MNADVMSX.img MNADVMSX_*.bin src/*.o *.o *.lis
