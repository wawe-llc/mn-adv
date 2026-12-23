#include <stdint.h>

typedef void (*AppReportFn)(const char *fmt, ...);

typedef struct {
    uint32_t state;
    uint32_t dol_off;
    uint32_t fst_off;
    uint32_t fst_sz;
    uint32_t dol_entry;
    uint32_t sec_idx;
} ApploaderState;

#define APPLDR_STATE_ADDR 0x81308000u
#define APPLDR_HDR_SCRATCH 0x81310000u
#define APPLDR_DOL_SCRATCH 0x81320000u

static void appldr_init(AppReportFn report) {
    (void)report;
    volatile ApploaderState *st = (volatile ApploaderState *)APPLDR_STATE_ADDR;
    st->state = 0;
    st->dol_off = 0;
    st->fst_off = 0;
    st->fst_sz = 0;
    st->dol_entry = 0x80003100u;
    st->sec_idx = 0;
}

static int appldr_main(void **dst_ram, uint32_t *len, uint32_t *dvd_off) {
    volatile ApploaderState *st = (volatile ApploaderState *)APPLDR_STATE_ADDR;

    if (st->state == 0) {
        *dst_ram = (void *)APPLDR_HDR_SCRATCH;
        *len = 0x2440u;
        *dvd_off = 0u;
        st->state = 1;
        return 1;
    }

    if (st->state == 1) {
        const volatile uint32_t *boot = (const volatile uint32_t *)APPLDR_HDR_SCRATCH;
        st->dol_off = boot[0x0420u >> 2];
        st->fst_off = boot[0x0424u >> 2];
        st->fst_sz  = boot[0x0428u >> 2];

        *dst_ram = (void *)APPLDR_DOL_SCRATCH;
        *len = 0x100u;
        *dvd_off = st->dol_off;
        st->sec_idx = 0;
        st->state = 2;
        return 1;
    }

    if (st->state == 2) {
        const volatile uint32_t *dol = (const volatile uint32_t *)APPLDR_DOL_SCRATCH;
        while (st->sec_idx < 18u) {
            uint32_t i = st->sec_idx++;
            uint32_t sec_off  = dol[i];
            uint32_t sec_addr = dol[18u + i];
            uint32_t sec_sz   = dol[36u + i];
            if (sec_sz != 0u && sec_addr != 0u) {
                *dst_ram = (void *)sec_addr;
                *len = (sec_sz + 31u) & ~31u;
                *dvd_off = st->dol_off + sec_off;
                return 1;
            }
        }

        /* Zero DOL BSS safely (avoiding low-mem OS globals < 0x80003100) */
        uint32_t bss_addr = dol[54u];
        uint32_t bss_sz   = dol[55u];
        if (bss_addr >= 0x80003100u && bss_sz > 0u) {
            volatile uint8_t *p = (volatile uint8_t *)bss_addr;
            for (uint32_t k = 0; k < bss_sz; k++) {
                p[k] = 0;
            }
        }
        st->dol_entry = dol[56u];

        /* Load FST to top of 24 MiB MEM1 and publish OS low-mem globals */
        uint32_t fst_aligned = (st->fst_sz + 31u) & ~31u;
        if (fst_aligned < 32u) fst_aligned = 32u;
        uint32_t fst_ram = 0x81800000u - fst_aligned;

        *(volatile uint32_t *)0x80000034u = fst_ram;
        *(volatile uint32_t *)0x80000038u = fst_ram;
        *(volatile uint32_t *)0x8000003Cu = st->fst_sz;

        *dst_ram = (void *)fst_ram;
        *len = fst_aligned;
        *dvd_off = st->fst_off;
        st->state = 3;
        return 1;
    }

    return 0;
}

static uint32_t appldr_close(void) {
    volatile ApploaderState *st = (volatile ApploaderState *)APPLDR_STATE_ADDR;
    return st->dol_entry;
}

__attribute__((section(".text.entry")))
void appldr_entry(uint32_t *init_fn, uint32_t *main_fn, uint32_t *close_fn) {
    *init_fn  = (uint32_t)&appldr_init;
    *main_fn  = (uint32_t)&appldr_main;
    *close_fn = (uint32_t)&appldr_close;
}
