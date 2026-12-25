.PHONY: all clean

CC ?= i586-pc-msdosdjgpp-gcc
CFLAGS := -O2 -Wall -Wextra -Wno-unused-parameter -Isrc
SRCS := src/main.c src/story.c src/save.c src/audio.c src/render.c
OBJS := $(SRCS:.c=.o)

all: MNADVDOS.EXE

MNADVDOS.EXE: $(OBJS)
	$(CC) $(CFLAGS) $(OBJS) -o $@

%.o: %.c
	$(CC) $(CFLAGS) -c $< -o $@

clean:
	rm -f $(OBJS) MNADVDOS.EXE
