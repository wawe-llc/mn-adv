CC = wcc
LD = wlink
CFLAGS = -q -ml -0 -bt=dos -os -Isrc
OBJS = main.obj story.obj save.obj audio.obj render.obj

all: MNADV98.EXE

MNADV98.EXE: $(OBJS)
	$(LD) system dos option quiet option stack=8192 name MNADV98.EXE file { $(OBJS) }

main.obj: src/main.c
	$(CC) $(CFLAGS) src/main.c -fo=$@

story.obj: src/story.c
	$(CC) $(CFLAGS) src/story.c -fo=$@

save.obj: src/save.c
	$(CC) $(CFLAGS) src/save.c -fo=$@

audio.obj: src/audio.c
	$(CC) $(CFLAGS) src/audio.c -fo=$@

render.obj: src/render.c
	$(CC) $(CFLAGS) src/render.c -fo=$@

clean: .SYMBOLIC
	rm -f *.obj MNADV98.EXE *.map
