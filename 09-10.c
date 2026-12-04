void proc_buf(uint8_t *buf, size_t len, uint8_t mode) {
    uint8_t acc = 0;
    for (size_t i = 0; i < len; i++) {
        if (mode & 0x01) {
            acc ^= buf[i];
            buf[i] = acc;
        } else {
            uint8_t tmp = buf[i];
            buf[i] ^= acc;
            acc = tmp;
        }
    }
    if (mode & 0x02) {
        buf[len - 1] = acc;
    }
}
