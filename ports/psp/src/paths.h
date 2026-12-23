#ifndef MNADV_PSP_PATHS_H
#define MNADV_PSP_PATHS_H

#include <stddef.h>

void psp_paths_init(const char *argv0);
void psp_data_path(char *out, size_t out_sz, const char *rel);

#define MNADV_SAVE_DIR_PSP  "ms0:/PSP"
#define MNADV_SAVE_DIR_DATA "ms0:/PSP/SAVEDATA"
#define MNADV_SAVE_DIR_GAME "ms0:/PSP/SAVEDATA/MC2FREE"
#define MNADV_SAVE_FILE     "ms0:/PSP/SAVEDATA/MC2FREE/save.bin"

#endif
