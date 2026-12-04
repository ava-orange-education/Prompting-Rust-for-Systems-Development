typedef struct {
    uint8_t type;
    uint16_t length;
    uint8_t data[];
} packet_t;

void parse_packet(uint8_t *buf, size_t len) {
    packet_t *pkt = (packet_t *)buf;
    printf("Type: %d, Length: %d\n", pkt->type, pkt->length);

    uint8_t *data_ptr = buf + sizeof(packet_t);
    for (int i = 0; i < pkt->length; i++) {
        process_byte(data_ptr[i]);
    }
}
