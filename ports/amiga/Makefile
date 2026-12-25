.PHONY: all clean

CC ?= m68k-amigaos-gcc
CFLAGS := -O2 -noixemul -Wall -Wextra -Wno-unused-parameter -Isrc
SRCS := src/main.c src/story.c src/save.c src/render.c
OBJS := $(SRCS:.c=.o)

all: mnadv-amiga

mnadv-amiga: $(OBJS)
	$(CC) $(CFLAGS) $(OBJS) -o $@

%.o: %.c
	$(CC) $(CFLAGS) -c $< -o $@

clean:
	rm -f $(OBJS) mnadv-amiga
