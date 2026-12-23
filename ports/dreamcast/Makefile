TARGET = mnadv-dc.elf
OBJS = src/main.o src/story.o src/render.o src/audio.o src/vmu.o

KOS_CFLAGS += -O2 -Wall -Wextra -std=gnu11 -Isrc

all: rm-elf $(TARGET)

include $(KOS_BASE)/Makefile.rules

clean: rm-elf
	-rm -f $(OBJS)

rm-elf:
	-rm -f $(TARGET)

$(TARGET): $(OBJS)
	kos-cc -o $(TARGET) $(OBJS)
