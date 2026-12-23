EE_BIN = SLUS_200.99

IRX_FILES = freesio2.irx freepad.irx mcman.irx mcserv.irx libsd.irx audsrv.irx cdfs.irx
IRX_OBJS  = $(IRX_FILES:.irx=_irx.o)
C_OBJS    = src/main.o src/story.o src/render.o src/audio.o src/mc.o
EE_OBJS   = $(C_OBJS) $(IRX_OBJS)

EE_INCS   = -Isrc -I$(GSKIT)/include
EE_CFLAGS = -O2 -Wall -Wextra -std=gnu11
EE_LDFLAGS = -L$(GSKIT)/lib
EE_LIBS   = -lgskit -ldmakit -laudsrv -lpad -lmc -lcdvd -lpatches -lc -lkernel

all: $(EE_BIN)

%_irx.c:
	$(PS2SDK)/bin/bin2c $(PS2SDK)/iop/irx/$*.irx $@ $*_irx

clean:
	rm -f $(EE_BIN) $(EE_OBJS) *_irx.c

include $(PS2SDK)/samples/Makefile.pref
include $(PS2SDK)/samples/Makefile.eeglobal
