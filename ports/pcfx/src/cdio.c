#include "cdio.h"
#include <eris/low/scsi.h>
#include <string.h>

#define CD_SECTOR_SIZE 2048u
#define MAX_TOC_ENTRIES 128u

static uint32_t g_data_base_lba = 0;
static uint32_t g_entry_count = 0;
static uint32_t g_bg_count = 0;
static PcfxDataEntry g_toc[MAX_TOC_ENTRIES];
static uint8_t g_scratch[128u * 1024u] __attribute__((aligned(4)));

static inline void out16(uint32_t port, uint16_t val) {
    asm volatile("out.h %0, 0[%1]" :: "r"(val), "r"(port));
}

static inline uint16_t in16(uint32_t port) {
    uint16_t val;
    asm volatile("in.h 0[%1], %0" : "=r"(val) : "r"(port));
    return val;
}

static void spin_delay(uint32_t count) {
    volatile uint32_t i;
    for (i = 0; i < count; i++) {
        asm volatile("nop");
    }
}

static int scsi_wait_bus_free(void) {
    for (uint32_t i = 0; i < 0x40000u; i++) {
        scsi_low_phase ph = eris_low_scsi_get_phase();
        if (ph == SCSI_LOW_PHASE_BUS_FREE) return 0;
        if (ph == SCSI_LOW_PHASE_DATA_IN) {
            uint8_t dummy[16];
            eris_low_scsi_data_in(dummy, sizeof(dummy));
        } else if (ph == SCSI_LOW_PHASE_STATUS) {
            eris_low_scsi_status();
        }
    }
    eris_low_scsi_abort();
    spin_delay(0x4000);
    return -1;
}

static int scsi_send_cmd(const uint8_t *cdb, int len) {
    scsi_wait_bus_free();

    out16(0x600, 3); out16(0x604, 0);
    out16(0x600, 0); out16(0x604, 0x84);
    spin_delay(0x400);
    out16(0x600, 1); out16(0x604, 1);
    spin_delay(0x400);
    out16(0x600, 1); out16(0x604, 5);
    spin_delay(0x400);

    uint32_t t = 0;
    while (eris_low_scsi_get_phase() == SCSI_LOW_PHASE_BUS_FREE) {
        if (++t > 0x100000u) return -1;
    }
    spin_delay(0x400);
    out16(0x600, 1); out16(0x604, 0);
    spin_delay(0x400);

    t = 0;
    while (eris_low_scsi_get_phase() != SCSI_LOW_PHASE_COMMAND) {
        if (++t > 0x100000u) return -1;
    }
    out16(0x600, 3); out16(0x604, 2);
    t = 0;
    while ((in16(0x602) & 0x20) == 0) {
        if (++t > 0x100000u) return -1;
    }

    for (int i = 0; eris_low_scsi_get_phase() == SCSI_LOW_PHASE_COMMAND; i++) {
        uint8_t b = (i < len) ? cdb[i] : 0;
        out16(0x600, 0); out16(0x604, b);
        out16(0x600, 1); out16(0x604, 1);
        out16(0x600, 1); out16(0x604, 0x11);
        while ((in16(0x602) & 0x20) != 0) {}
        out16(0x600, 1); out16(0x604, 1);
        while ((in16(0x602) & 0x20) == 0) {}
    }
    out16(0x600, 1); out16(0x604, 0);
    out16(0x600, 3); out16(0x604, 0);
    return 0;
}

static int scsi_read_chunk(uint32_t abs_lba, uint8_t *dst, uint32_t sectors) {
    uint8_t cdb[10];
    memset(cdb, 0, sizeof(cdb));
    cdb[0] = 0x28; /* READ(10) */
    cdb[2] = (uint8_t)((abs_lba >> 24) & 0xFFu);
    cdb[3] = (uint8_t)((abs_lba >> 16) & 0xFFu);
    cdb[4] = (uint8_t)((abs_lba >> 8) & 0xFFu);
    cdb[5] = (uint8_t)(abs_lba & 0xFFu);
    cdb[7] = (uint8_t)((sectors >> 8) & 0xFFu);
    cdb[8] = (uint8_t)(sectors & 0xFFu);

    if (scsi_send_cmd(cdb, 10) != 0) return -1;
    spin_delay(0x400);
    uint32_t got = eris_low_scsi_data_in(dst, sectors * CD_SECTOR_SIZE);
    while (eris_low_scsi_get_phase() == SCSI_LOW_PHASE_DATA_IN) {
        uint8_t dummy[16];
        eris_low_scsi_data_in(dummy, sizeof(dummy));
    }
    spin_delay(0x400);
    int st = (int)eris_low_scsi_status();
    if (st != SCSI_LOW_STATUS_GOOD && st != SCSI_LOW_STATUS_MISC) {
        return -1;
    }
    return (got >= sectors * CD_SECTOR_SIZE) ? 0 : -1;
}

int cdio_read_sectors(uint32_t abs_lba, uint8_t *dst, uint32_t sectors) {
    uint32_t done = 0;
    while (done < sectors) {
        uint32_t chunk = sectors - done;
        if (chunk > 32u) chunk = 32u;
        int ok = -1;
        for (int attempt = 0; attempt < 4; attempt++) {
            if (scsi_read_chunk(abs_lba + done, dst + done * CD_SECTOR_SIZE, chunk) == 0) {
                ok = 0;
                break;
            }
            spin_delay(0x4000);
        }
        if (ok != 0) return -1;
        done += chunk;
    }
    return 0;
}

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t entry_count;
    uint32_t bg_count;
} PcfxTocHeader;

int cdio_init(uint32_t data_base_lba) {
    g_data_base_lba = data_base_lba;
    if (cdio_read_sectors(data_base_lba, g_scratch, 1) != 0) {
        return -1;
    }
    PcfxTocHeader hdr;
    memcpy(&hdr, g_scratch, sizeof(hdr));
    if (memcmp(hdr.magic, "MC2D", 4) != 0 || hdr.version != 1) {
        return -1;
    }
    if (hdr.entry_count > MAX_TOC_ENTRIES) {
        return -1;
    }
    g_entry_count = hdr.entry_count;
    g_bg_count = hdr.bg_count;
    memcpy(g_toc, g_scratch + sizeof(hdr), g_entry_count * sizeof(PcfxDataEntry));
    return 0;
}

uint32_t cdio_bg_count(void) {
    return g_bg_count;
}

uint32_t cdio_entry_size(uint32_t idx) {
    if (idx >= g_entry_count) return 0;
    return g_toc[idx].byte_size;
}

int cdio_entry_loc(uint32_t idx, uint32_t *out_abs_lba, uint32_t *out_bytes) {
    if (idx >= g_entry_count) return -1;
    if (out_abs_lba) *out_abs_lba = g_data_base_lba + g_toc[idx].rel_lba;
    if (out_bytes) *out_bytes = g_toc[idx].byte_size;
    return 0;
}

int cdio_read_entry(uint32_t idx, uint8_t *dst, uint32_t max_bytes, uint32_t *out_bytes) {
    if (idx >= g_entry_count) return -1;
    const PcfxDataEntry *e = &g_toc[idx];
    uint32_t secs = (e->byte_size + CD_SECTOR_SIZE - 1u) / CD_SECTOR_SIZE;
    if (secs * CD_SECTOR_SIZE > max_bytes) return -1;
    if (cdio_read_sectors(g_data_base_lba + e->rel_lba, dst, secs) != 0) return -1;
    if (out_bytes) *out_bytes = e->byte_size;
    return 0;
}

uint8_t *cdio_scratch(void) {
    return g_scratch;
}

int cdio_cdda_play(uint32_t start_lba, uint32_t frame_count) {
    if (frame_count == 0) return -1;
    uint32_t end_lba = start_lba + frame_count;

    /* NEC vendor 0xD8: Set CD-DA playback start LBA (0x00 = LBA mode in cdb[9]) */
    uint8_t cdb_start[10];
    memset(cdb_start, 0, sizeof(cdb_start));
    cdb_start[0] = 0xD8;
    cdb_start[2] = (uint8_t)((start_lba >> 16) & 0xFFu);
    cdb_start[3] = (uint8_t)((start_lba >> 8) & 0xFFu);
    cdb_start[4] = (uint8_t)(start_lba & 0xFFu);
    cdb_start[9] = 0x00; /* LBA addressing */
    if (scsi_send_cmd(cdb_start, 10) != 0) return -1;
    spin_delay(0x400);
    eris_low_scsi_status();

    /* NEC vendor 0xD9: Set end LBA and play (cdb[1] = 1 -> auto repeat/loop, or 3 -> play once) */
    uint8_t cdb_end[10];
    memset(cdb_end, 0, sizeof(cdb_end));
    cdb_end[0] = 0xD9;
    cdb_end[1] = 0x01; /* Repeat mode */
    cdb_end[2] = (uint8_t)((end_lba >> 16) & 0xFFu);
    cdb_end[3] = (uint8_t)((end_lba >> 8) & 0xFFu);
    cdb_end[4] = (uint8_t)(end_lba & 0xFFu);
    cdb_end[9] = 0x00; /* LBA addressing */
    if (scsi_send_cmd(cdb_end, 10) != 0) return -1;
    spin_delay(0x400);
    eris_low_scsi_status();
    return 0;
}

void cdio_cdda_stop(void) {
    uint8_t cdb[10];
    memset(cdb, 0, sizeof(cdb));
    cdb[0] = 0xDA; /* NEC Pause/Stop Audio */
    if (scsi_send_cmd(cdb, 10) == 0) {
        spin_delay(0x400);
        eris_low_scsi_status();
    }
}

int cdio_cdda_is_playing(void) {
    uint8_t cdb[10];
    uint8_t subq[10];
    memset(cdb, 0, sizeof(cdb));
    memset(subq, 0, sizeof(subq));
    cdb[0] = 0xDD; /* NEC Read Subchannel Q (or standard 0x42) */
    if (scsi_send_cmd(cdb, 10) != 0) return 0;
    spin_delay(0x400);
    uint32_t got = eris_low_scsi_data_in(subq, 10);
    while (eris_low_scsi_get_phase() == SCSI_LOW_PHASE_DATA_IN) {
        uint8_t dummy[8];
        eris_low_scsi_data_in(dummy, sizeof(dummy));
    }
    spin_delay(0x400);
    eris_low_scsi_status();
    if (got >= 1) {
        /* 0x00 = playing, 0x02 = paused, 0x03 = stopped */
        return (subq[0] == 0x00) ? 1 : 0;
    }
    return 0;
}
